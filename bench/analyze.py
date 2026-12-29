#!/usr/bin/env python3
"""Sub-sample aligned audio analyzer for dry vs. wet characterization reels."""

from __future__ import annotations

import argparse
import json
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np
import soundfile as sf
from scipy import signal


def load_stereo_f64(path: Path) -> tuple[int, np.ndarray]:
    data, sr = sf.read(str(path), dtype="float64", always_2d=True)
    if data.shape[1] == 1:
        data = np.repeat(data, 2, axis=1)
    return sr, data[:, :2]


def find_fractional_lag(ref_sig: np.ndarray, wet_sig: np.ndarray) -> float:
    """Return sample lag such that wet_sig[lag : lag + len(ref_sig)] aligns to ref_sig."""
    r = ref_sig - np.mean(ref_sig)
    w = wet_sig - np.mean(wet_sig)
    corr = signal.correlate(w, r, mode="full", method="fft")
    idx = int(np.argmax(np.abs(corr)))
    lag = idx - (len(r) - 1)
    # Parabolic sub-sample refinement
    if 0 < idx < len(corr) - 1:
        y0, y1, y2 = abs(corr[idx - 1]), abs(corr[idx]), abs(corr[idx + 1])
        denom = y0 - 2.0 * y1 + y2
        if abs(denom) > 1e-18:
            delta = 0.5 * (y0 - y2) / denom
            lag = lag + float(np.clip(delta, -0.5, 0.5))
    return float(lag)


def align_wet_to_dry(dry: np.ndarray, wet: np.ndarray, sr: int, manifest: dict) -> tuple[np.ndarray, float]:
    seg = manifest["segments"]["sync_start"]
    s0, s1 = seg["start_sample"], seg["end_sample"]
    chirp = dry[s0:s1, 0]
    wet_mono = 0.5 * (wet[:, 0] + wet[:, 1])

    # Restrict search to leading window so sync_start can never lock onto trailing audio/sync_end.
    # Allows up to max(5 s, extra recording length + 1 s) of latency/lead-in.
    n = dry.shape[0]
    search_end = min(len(wet_mono), max(s1 + 5 * sr, len(wet_mono) - (n - s1) + sr))
    chirp_lag = find_fractional_lag(chirp, wet_mono[:search_end])
    offset = chirp_lag - s0

    # Exact integer shift + FFT fractional phase shift (0.000 dB magnitude error across 20 Hz..20 kHz).
    int_off = int(np.floor(offset))
    frac = float(offset - int_off)
    shifted = np.zeros_like(dry)
    src_start = max(0, int_off)
    dst_start = max(0, -int_off)
    copy_len = min(wet.shape[0] - src_start, n - dst_start)
    if copy_len > 0:
        shifted[dst_start : dst_start + copy_len] = wet[src_start : src_start + copy_len]

    if abs(frac) > 1e-9:
        freqs = np.fft.rfftfreq(n)
        phase_shift = np.exp(1j * 2.0 * np.pi * freqs * frac)
        aligned = np.empty_like(shifted)
        for ch in range(2):
            spec = np.fft.rfft(shifted[:, ch])
            aligned[:, ch] = np.fft.irfft(spec * phase_shift, n=n)
    else:
        aligned = shifted
    return aligned, offset


def octave_smooth(freqs: np.ndarray, vals: np.ndarray, fraction: float = 1.0 / 24.0) -> np.ndarray:
    """Log-frequency fractional-octave smoothing."""
    half = 2.0 ** (fraction / 2.0)
    out = np.empty_like(vals)
    for i, f in enumerate(freqs):
        lo, hi = f / half, f * half
        mask = (freqs >= lo) & (freqs <= hi)
        out[i] = float(np.mean(vals[mask])) if np.any(mask) else vals[i]
    return out


def analyze_pair(dry: np.ndarray, wet_raw: np.ndarray, sr: int, manifest: dict) -> dict:
    wet, offset_samples = align_wet_to_dry(dry, wet_raw, sr, manifest)
    segs = manifest["segments"]

    # 1. Frequency & phase response from log sine sweep (via FFT ratio / regularized deconvolution)
    sw = segs["sweep"]
    a, b = sw["start_sample"], sw["end_sample"]
    dry_sw = 0.5 * (dry[a:b, 0] + dry[a:b, 1])
    wet_sw = 0.5 * (wet[a:b, 0] + wet[a:b, 1])
    dry_sw = dry_sw - np.mean(dry_sw)
    wet_sw = wet_sw - np.mean(wet_sw)
    n_fft = 1 << int(np.ceil(np.log2(len(dry_sw) * 2)))
    win = np.hanning(len(dry_sw))
    D = np.fft.rfft(dry_sw * win, n=n_fft)
    W = np.fft.rfft(wet_sw * win, n=n_fft)
    f_all = np.fft.rfftfreq(n_fft, 1.0 / sr)
    d_mag = np.abs(D)
    eps = np.max(d_mag) * 1e-4
    H = W * np.conj(D) / (d_mag * d_mag + eps * eps)
    H[f_all < 10.0] = 0.0

    # Sample onto a clean 256-point log grid from 20 Hz to 20 kHz
    # Apply Farina linear-IR time windowing around t=0 ([-120 ms, +250 ms] with 20 ms cosine tapers)
    # so negative-lag nonlinear harmonic impulses (<= -792 ms) cannot fold back into |H|
    # while keeping full low-frequency impulse resolution down to 20 Hz.
    ir = np.fft.irfft(H, n=n_fft)
    pre = int(round(0.120 * sr))
    post = int(round(0.250 * sr))
    taper = int(round(0.020 * sr))
    ir_win = np.zeros_like(ir)
    w_post = np.ones(post, dtype=np.float64)
    w_post[-taper:] = 0.5 * (1.0 + np.cos(np.linspace(0.0, np.pi, taper)))
    ir_win[:post] = ir[:post] * w_post
    w_pre = np.ones(pre, dtype=np.float64)
    w_pre[:taper] = 0.5 * (1.0 - np.cos(np.linspace(0.0, np.pi, taper)))
    ir_win[-pre:] = ir[-pre:] * w_pre
    H_lin = np.fft.rfft(ir_win, n=n_fft)

    grid_freqs = np.geomspace(20.0, 20_000.0, 256)
    mag_db_raw = 20.0 * np.log10(np.maximum(np.abs(H_lin), 1e-12))
    phase_deg_raw = np.degrees(np.angle(H_lin))
    mag_grid = octave_smooth(grid_freqs, np.interp(grid_freqs, f_all, mag_db_raw), 1.0 / 24.0)
    phase_grid = np.interp(grid_freqs, f_all, np.unwrap(np.radians(phase_deg_raw)))
    phase_grid_deg = np.degrees(phase_grid)

    # 2. Harmonic distortion from pure tones (H2..H5 relative to fundamental + THD%)
    harmonics: dict[str, dict] = {}
    for key in ("tone_100_-24", "tone_100_-12", "tone_100_-6", "tone_1000_-24", "tone_1000_-12", "tone_1000_-6"):
        seg = segs[key]
        # trim 100 ms from each end to skip fades/settling
        pad = int(0.1 * sr)
        x = 0.5 * (wet[seg["start_sample"] + pad : seg["end_sample"] - pad, 0] + wet[seg["start_sample"] + pad : seg["end_sample"] - pad, 1])
        f0 = float(seg["freq_hz"])
        wn = np.hanning(len(x))
        spec = np.abs(np.fft.rfft(x * wn)) / (np.sum(wn) * 0.5)
        freqs = np.fft.rfftfreq(len(x), 1.0 / sr)

        def peak_near(target_hz: float) -> float:
            mask = (freqs >= target_hz - 4.0) & (freqs <= target_hz + 4.0)
            return float(np.max(spec[mask])) if np.any(mask) else 0.0

        h1 = max(peak_near(f0), 1e-15)
        h_vals = {}
        sq_sum = 0.0
        for order in (2, 3, 4, 5):
            if f0 * order >= sr * 0.48:
                continue
            amp = peak_near(f0 * order)
            sq_sum += amp * amp
            h_vals[f"H{order}_dBc"] = round(float(20.0 * np.log10(max(amp / h1, 1e-12))), 2)
        thd_pct = 100.0 * np.sqrt(sq_sum) / h1
        harmonics[key] = {"freq_hz": f0, "peak_db": seg["peak_db"], "thd_pct": round(float(thd_pct), 4), **h_vals}

    # 3. Multitone IMD floor (ratio of non-tone energy to tone energy)
    mt = segs["multitone"]
    pad = int(0.1 * sr)
    mx = 0.5 * (wet[mt["start_sample"] + pad : mt["end_sample"] - pad, 0] + wet[mt["start_sample"] + pad : mt["end_sample"] - pad, 1])
    mw = np.hanning(len(mx))
    ms = np.abs(np.fft.rfft(mx * mw)) ** 2
    mf = np.fft.rfftfreq(len(mx), 1.0 / sr)
    tone_mask = np.zeros_like(mf, dtype=bool)
    for tf in mt["freqs_hz"]:
        tone_mask |= np.abs(mf - tf) <= 6.0
    band_mask = (mf >= 20.0) & (mf <= 20_000.0)
    tone_power = float(np.sum(ms[tone_mask & band_mask]))
    noise_power = float(np.sum(ms[(~tone_mask) & band_mask]))
    imd_db = 10.0 * np.log10(max(noise_power, 1e-30) / max(tone_power, 1e-30))

    # 4. Musical segment RMS delta & delay-aligned ESR
    mus = segs["music"]
    d_mus = dry[mus["start_sample"] : mus["end_sample"]]
    w_mus = wet[mus["start_sample"] : mus["end_sample"]]
    dry_rms = float(np.sqrt(np.mean(d_mus * d_mus)))
    wet_rms = float(np.sqrt(np.mean(w_mus * w_mus)))
    level_delta_db = float(20.0 * np.log10(max(wet_rms, 1e-12) / max(dry_rms, 1e-12)))
    err = w_mus - d_mus
    esr = float(np.sum(err * err) / max(np.sum(d_mus * d_mus), 1e-30))
    esr_db = float(10.0 * np.log10(max(esr, 1e-12)))

    return {
        "sample_rate": sr,
        "alignment_offset_samples": round(offset_samples, 3),
        "freq_hz": [round(float(f), 3) for f in grid_freqs],
        "mag_db": [round(float(v), 4) for v in mag_grid],
        "phase_deg": [round(float(v), 3) for v in phase_grid_deg],
        "harmonics": harmonics,
        "multitone_imd_db": round(float(imd_db), 2),
        "music_level_delta_db": round(level_delta_db, 3),
        "music_esr_db": round(esr_db, 2),
    }


def plot_analysis(result: dict, title: str, out_png: Path) -> None:
    plt.rcParams.update(
        {
            "figure.facecolor": "#121417",
            "axes.facecolor": "#181b20",
            "axes.edgecolor": "#303640",
            "axes.labelcolor": "#dce1e8",
            "xtick.color": "#9aa4b2",
            "ytick.color": "#9aa4b2",
            "text.color": "#eef1f5",
            "grid.color": "#262b33",
        }
    )
    fig, axes = plt.subplots(3, 1, figsize=(10, 9), dpi=140)
    freqs = np.asarray(result["freq_hz"])

    ax = axes[0]
    ax.semilogx(freqs, result["mag_db"], color="#ff9d42", lw=2.0)
    ax.set_title(title, fontsize=13, fontweight="bold", pad=10)
    ax.set_ylabel("Magnitude (dB)")
    ax.set_xlim(20, 20_000)
    ax.grid(True, which="both", alpha=0.6)

    ax = axes[1]
    ax.semilogx(freqs, result["phase_deg"], color="#57c7ff", lw=1.6)
    ax.set_ylabel("Phase (deg)")
    ax.set_xlabel("Frequency (Hz)")
    ax.set_xlim(20, 20_000)
    ax.grid(True, which="both", alpha=0.6)

    ax = axes[2]
    h_ref = result["harmonics"]["tone_1000_-6"]
    orders = ["H2", "H3", "H4", "H5"]
    vals = [h_ref.get(f"{o}_dBc", -120.0) for o in orders]
    bars = ax.bar(orders, vals, color=["#ff7b54", "#ffd166", "#6ee7b7", "#818cf8"])
    ax.set_ylim(-130, 0)
    ax.set_ylabel("Level (dBc)")
    ax.set_title(
        f"1 kHz @ -6 dBFS Harmonics (THD {h_ref['thd_pct']:.3f}%, IMD {result['multitone_imd_db']:.1f} dB, ESR {result['music_esr_db']:.1f} dB)",
        fontsize=10,
    )
    ax.grid(True, axis="y", alpha=0.6)
    for bar, v in zip(bars, vals):
        ax.text(bar.get_x() + bar.get_width() / 2, v + 2.5, f"{v:.1f}", ha="center", va="bottom", fontsize=9)

    fig.tight_layout()
    out_png.parent.mkdir(parents=True, exist_ok=True)
    fig.savefig(str(out_png), facecolor=fig.get_facecolor())
    plt.close(fig)


def main() -> None:
    parser = argparse.ArgumentParser(description="Analyze a wet capture reel against dry.")
    parser.add_argument("--dry", required=True, type=Path)
    parser.add_argument("--wet", required=True, type=Path)
    parser.add_argument("--manifest", type=Path, default=None)
    parser.add_argument("--out", required=True, type=Path, help="Output prefix (writes .json and .png)")
    parser.add_argument("--title", default=None)
    args = parser.parse_args()

    manifest_path = args.manifest or args.dry.with_name("dry_reel_manifest.json")
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    sr_d, dry = load_stereo_f64(args.dry)
    sr_w, wet = load_stereo_f64(args.wet)
    if sr_d != sr_w:
        raise ValueError(f"sample rate mismatch: dry={sr_d} wet={sr_w}")

    result = analyze_pair(dry, wet, sr_d, manifest)
    json_path = args.out.with_suffix(".json")
    png_path = args.out.with_suffix(".png")
    json_path.parent.mkdir(parents=True, exist_ok=True)
    json_path.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    plot_analysis(result, args.title or args.wet.stem, png_path)
    print(f"Wrote {json_path} and {png_path} (offset={result['alignment_offset_samples']:.3f} samples)")


if __name__ == "__main__":
    main()
