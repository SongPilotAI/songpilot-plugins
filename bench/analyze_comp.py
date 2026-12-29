#!/usr/bin/env python3
"""Sub-sample aligned compressor analyzer for dry vs. wet characterization reels."""

from __future__ import annotations

import argparse
import json
from pathlib import Path

import numpy as np

from analyze import align_wet_to_dry, find_fractional_lag, load_stereo_f64, octave_smooth


def _rms_db(x: np.ndarray) -> float:
    return float(20.0 * np.log10(max(float(np.sqrt(np.mean(x * x))), 1e-12)))


def _measure_envelope_probe(dry_m: np.ndarray, wet_m: np.ndarray, sr: int, seg: dict) -> dict:
    s0, s1 = seg["start_sample"], seg["end_sample"]
    att = seg["attack_sample"]
    rel = seg["release_sample"]
    win = max(1, int(round(0.001 * sr)))  # 1 ms RMS frames

    d_seg = dry_m[s0:s1]
    w_seg = wet_m[s0:s1]
    n_frames = len(d_seg) // win
    t_ms: list[float] = []
    gr_db: list[float] = []
    for i in range(n_frames):
        a = i * win
        b = a + win
        d_r = float(np.sqrt(np.mean(d_seg[a:b] ** 2)))
        w_r = float(np.sqrt(np.mean(w_seg[a:b] ** 2)))
        gr_db.append(round(float(20.0 * np.log10(max(w_r, 1e-12) / max(d_r, 1e-12))), 3))
        t_ms.append(round((s0 + a - att) * 1000.0 / sr, 2))

    # Baseline low-level gain (first 40 ms..pre-15 ms if available)
    pre_f = max(1, int((att - s0 - int(0.015 * sr)) // win))
    start_f = min(max(0, int(0.015 * sr) // win), pre_f - 1)
    base_db = float(np.median(gr_db[start_f:pre_f])) if pre_f > start_f else gr_db[0]

    att_f = (att - s0) // win
    rel_f = (rel - s0) // win
    high_frames = gr_db[att_f:rel_f]
    if len(high_frames) >= 100:
        # Steady GR at end of loud burst
        steady_db = float(np.median(high_frames[-min(150, len(high_frames) // 2) :]))
    else:
        steady_db = float(np.min(high_frames)) if len(high_frames) > 0 else base_db
    gr_delta = steady_db - base_db  # negative when compressing

    # Peak overshoot (positive dB above steady state during attack)
    overshoot_db = float(max(high_frames) - steady_db) if len(high_frames) > 0 else 0.0

    def crossing_ms(arr: list[float], start_idx: int, target_val: float, going_down: bool) -> float | None:
        for j in range(start_idx, len(arr)):
            if (going_down and arr[j] <= target_val) or ((not going_down) and arr[j] >= target_val):
                return round((j - start_idx) * 1.0, 2)
        return None

    att_63_ms = None
    att_90_ms = None
    rel_63_ms = None
    rel_90_ms = None
    if gr_delta < -0.5:
        att_63_ms = crossing_ms(gr_db, att_f, base_db + 0.63 * gr_delta, going_down=True)
        att_90_ms = crossing_ms(gr_db, att_f, base_db + 0.90 * gr_delta, going_down=True)
        # Measure release from end of loud burst back toward baseline
        rel_start_db = gr_db[min(rel_f, len(gr_db) - 1)]
        rel_span = base_db - rel_start_db
        if rel_span > 0.5:
            rel_63_ms = crossing_ms(gr_db, rel_f, rel_start_db + 0.63 * rel_span, going_down=False)
            rel_90_ms = crossing_ms(gr_db, rel_f, rel_start_db + 0.90 * rel_span, going_down=False)

    return {
        "baseline_db": round(base_db, 3),
        "steady_gr_db": round(steady_db, 3),
        "effective_gr_db": round(gr_delta, 3),
        "overshoot_db": round(overshoot_db, 3),
        "attack_63_ms": att_63_ms,
        "attack_90_ms": att_90_ms,
        "release_63_ms": rel_63_ms,
        "release_90_ms": rel_90_ms,
        "t_ms": t_ms,
        "gr_db": gr_db,
    }


def analyze_comp_pair(dry: np.ndarray, wet_raw: np.ndarray, sr: int, manifest: dict, channel: str = "auto") -> dict:
    raw_l_db = _rms_db(wet_raw[:, 0])
    raw_r_db = _rms_db(wet_raw[:, 1])
    raw_lr_diff = raw_l_db - raw_r_db

    if channel == "0" or (channel == "auto" and abs(raw_lr_diff) > 2.5):
        dry_use = np.repeat(dry[:, 0:1], 2, axis=1)
        wet_use = np.repeat(wet_raw[:, 0:1], 2, axis=1)
        analyzed_ch = "ch0_mono"
    elif channel == "1":
        dry_use = np.repeat(dry[:, 1:2], 2, axis=1)
        wet_use = np.repeat(wet_raw[:, 1:2], 2, axis=1)
        analyzed_ch = "ch1_mono"
    else:
        dry_use = dry
        wet_use = wet_raw
        analyzed_ch = "stereo_avg"

    wet, offset_samples = align_wet_to_dry(dry_use, wet_use, sr, manifest)
    segs = manifest["segments"]

    # Check L/R channel balance on the active dynamic segment (from raw un-collapsed wet)
    ms_seg = segs["music_drums"]
    l_rms = _rms_db(wet_raw[min(ms_seg["start_sample"], len(wet_raw) - 1) : min(ms_seg["end_sample"], len(wet_raw)), 0])
    r_rms = _rms_db(wet_raw[min(ms_seg["start_sample"], len(wet_raw) - 1) : min(ms_seg["end_sample"], len(wet_raw)), 1])
    lr_rms_diff_db = l_rms - r_rms

    # Check trailing sync drift
    se = segs["sync_end"]
    end_chirp = dry_use[se["start_sample"] : se["end_sample"], 0]
    wet_m = 0.5 * (wet[:, 0] + wet[:, 1])
    dry_m = 0.5 * (dry_use[:, 0] + dry_use[:, 1])
    end_lag = find_fractional_lag(end_chirp, wet_m[max(0, se["start_sample"] - 2000) : min(len(wet_m), se["end_sample"] + 2000)])
    drift_samples = (end_lag - 2000) if se["start_sample"] >= 2000 else (end_lag - se["start_sample"])

    # 1. Transfer staircase (final 150 ms of each step)
    lad = segs["transfer_ladder"]
    tail_n = int(round(0.150 * sr))
    transfer_steps = []
    for st in lad["steps"]:
        a = st["end_sample"] - int(round(0.020 * sr)) - tail_n
        b = st["end_sample"] - int(round(0.020 * sr))
        in_db = _rms_db(dry_m[a:b])
        out_db = _rms_db(wet_m[a:b])
        transfer_steps.append(
            {
                "peak_db": st["peak_db"],
                "in_rms_db": round(in_db, 3),
                "out_rms_db": round(out_db, 3),
                "gain_db": round(out_db - in_db, 3),
            }
        )
    xs = np.array([s["in_rms_db"] for s in transfer_steps[-4:]])
    ys = np.array([s["out_rms_db"] for s in transfer_steps[-4:]])
    slope = float(np.polyfit(xs, ys, 1)[0])
    est_ratio = (1.0 / slope) if slope > 0.01 else 999.0

    # 2. Envelope probes
    env_1 = _measure_envelope_probe(dry_m, wet_m, sr, segs["env_step_1"])
    env_2 = _measure_envelope_probe(dry_m, wet_m, sr, segs["env_step_2"])
    env_tr = _measure_envelope_probe(dry_m, wet_m, sr, segs["env_transient"])

    # 3. Sidechain / detector frequency sensitivity (last 250 ms of each 600 ms burst)
    sc_freq_gr_db = {}
    sc_tail = int(round(0.250 * sr))
    sc_pad = int(round(0.030 * sr))
    for f_hz in (50, 100, 400, 1000, 6000):
        seg = segs[f"sc_{f_hz}"]
        b = seg["end_sample"] - sc_pad
        a = b - sc_tail
        sc_freq_gr_db[str(f_hz)] = round(_rms_db(wet_m[a:b]) - _rms_db(dry_m[a:b]), 3)

    # 4. Pure-tone harmonics (H2..H5 dBc + THD%)
    harmonics: dict[str, dict] = {}
    pad = int(0.10 * sr)
    for key in ("tone_100_-18", "tone_100_-6", "tone_1000_-24", "tone_1000_-12", "tone_1000_-6"):
        seg = segs[key]
        x = wet_m[seg["start_sample"] + pad : seg["end_sample"] - pad]
        f0 = float(seg["freq_hz"])
        wn = np.hanning(len(x))
        spec = np.abs(np.fft.rfft(x * wn)) / (np.sum(wn) * 0.5)
        freqs = np.fft.rfftfreq(len(x), 1.0 / sr)

        def peak_near(target_hz: float) -> float:
            m = (freqs >= target_hz - 4.0) & (freqs <= target_hz + 4.0)
            return float(np.max(spec[m])) if np.any(m) else 0.0

        h1 = max(peak_near(f0), 1e-15)
        h_vals = {}
        sq_sum = 0.0
        for order in (2, 3, 4, 5):
            if f0 * order >= sr * 0.48:
                continue
            amp = peak_near(f0 * order)
            sq_sum += amp * amp
            h_vals[f"H{order}_dBc"] = round(float(20.0 * np.log10(max(amp / h1, 1e-12))), 2)
        harmonics[key] = {
            "freq_hz": f0,
            "peak_db": seg["peak_db"],
            "thd_pct": round(float(100.0 * np.sqrt(sq_sum) / h1), 4),
            **h_vals,
        }

    # 5. Two-tone IMD (600 + 2300 Hz)
    imd_seg = segs["imd_2tone"]
    ix = wet_m[imd_seg["start_sample"] + pad : imd_seg["end_sample"] - pad]
    iw = np.hanning(len(ix))
    ispec = np.abs(np.fft.rfft(ix * iw)) ** 2
    ifreqs = np.fft.rfftfreq(len(ix), 1.0 / sr)
    tone_mask = np.zeros_like(ifreqs, dtype=bool)
    for tf in imd_seg["freqs_hz"]:
        tone_mask |= np.abs(ifreqs - tf) <= 8.0
    band_mask = (ifreqs >= 20.0) & (ifreqs <= 20_000.0)
    imd_db = 10.0 * np.log10(max(float(np.sum(ispec[(~tone_mask) & band_mask])), 1e-30) / max(float(np.sum(ispec[tone_mask & band_mask])), 1e-30))

    # 6. Low-level sweep (256-pt log magnitude & phase)
    sw = segs["sweep"]
    a, b = sw["start_sample"], sw["end_sample"]
    dry_sw = dry_m[a:b]
    wet_sw = wet_m[a:b]
    n_fft = 1 << int(np.ceil(np.log2(len(dry_sw) * 2)))
    win = np.hanning(len(dry_sw))
    D = np.fft.rfft(dry_sw * win, n=n_fft)
    W = np.fft.rfft(wet_sw * win, n=n_fft)
    f_all = np.fft.rfftfreq(n_fft, 1.0 / sr)
    d_mag = np.abs(D)
    eps = np.max(d_mag) * 1e-4
    H = W * np.conj(D) / (d_mag * d_mag + eps * eps)
    grid_freqs = np.geomspace(20.0, 20_000.0, 256)
    mag_db = octave_smooth(grid_freqs, np.interp(grid_freqs, f_all, 20.0 * np.log10(np.maximum(np.abs(H), 1e-12))), 1.0 / 24.0)
    phase_deg = np.degrees(np.interp(grid_freqs, f_all, np.unwrap(np.angle(H))))

    # 7. Dynamic music segment metrics
    d_mus = dry_use[ms_seg["start_sample"] : ms_seg["end_sample"]]
    w_mus = wet[ms_seg["start_sample"] : ms_seg["end_sample"]]
    d_rms_db = _rms_db(d_mus)
    w_rms_db = _rms_db(w_mus)
    d_pk_db = float(20.0 * np.log10(max(float(np.max(np.abs(d_mus))), 1e-12)))
    w_pk_db = float(20.0 * np.log10(max(float(np.max(np.abs(w_mus))), 1e-12)))
    err = w_mus - d_mus
    esr_db = float(10.0 * np.log10(max(float(np.sum(err * err)) / max(float(np.sum(d_mus * d_mus)), 1e-30), 1e-12)))

    return {
        "sample_rate": sr,
        "analyzed_channel": analyzed_ch,
        "alignment_offset_samples": round(offset_samples, 3),
        "sync_end_drift_samples": round(float(drift_samples), 3),
        "lr_rms_diff_db": round(float(lr_rms_diff_db), 3),
        "transfer_curve": {
            "steps": transfer_steps,
            "top4_slope": round(slope, 4),
            "est_ratio": round(est_ratio, 2),
        },
        "envelope": {
            "env_step_1": env_1,
            "env_step_2": env_2,
            "env_transient": env_tr,
        },
        "sc_freq_gr_db": sc_freq_gr_db,
        "harmonics": harmonics,
        "imd_2tone_db": round(float(imd_db), 2),
        "freq_hz": [round(float(f), 3) for f in grid_freqs],
        "mag_db": [round(float(v), 4) for v in mag_db],
        "phase_deg": [round(float(v), 3) for v in phase_deg],
        "music": {
            "rms_delta_db": round(w_rms_db - d_rms_db, 3),
            "peak_delta_db": round(w_pk_db - d_pk_db, 3),
            "crest_delta_db": round((w_pk_db - w_rms_db) - (d_pk_db - d_rms_db), 3),
            "esr_db": round(esr_db, 2),
        },
    }


def main() -> None:
    parser = argparse.ArgumentParser(description="Analyze a wet compressor reel against dry.")
    parser.add_argument("--dry", required=True, type=Path)
    parser.add_argument("--wet", required=True, type=Path)
    parser.add_argument("--manifest", type=Path, default=None)
    parser.add_argument("--out", required=True, type=Path, help="Output JSON prefix (writes .json)")
    parser.add_argument("--channel", choices=("auto", "0", "1", "avg"), default="auto")
    args = parser.parse_args()

    manifest_path = args.manifest or args.dry.with_name("dry_comp_reel_manifest.json")
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    sr_d, dry = load_stereo_f64(args.dry)
    sr_w, wet = load_stereo_f64(args.wet)
    if sr_d != sr_w:
        raise ValueError(f"sample rate mismatch: dry={sr_d} wet={sr_w}")

    res = analyze_comp_pair(dry, wet, sr_d, manifest, channel=args.channel)
    out_json = args.out.with_suffix(".json")
    out_json.parent.mkdir(parents=True, exist_ok=True)
    out_json.write_text(json.dumps(res, indent=2) + "\n", encoding="utf-8")
    e1 = res["envelope"]["env_step_1"]
    h1k = res["harmonics"]["tone_1000_-6"]
    print(
        f"Wrote {out_json} [{res['analyzed_channel']}] | offset={res['alignment_offset_samples']:.3f} drift={res['sync_end_drift_samples']:.3f} "
        f"lr_diff={res['lr_rms_diff_db']:+.2f} dB | GR={e1['effective_gr_db']:+.2f} dB "
        f"ratio~{res['transfer_curve']['est_ratio']:.2f}:1 att90={e1['attack_90_ms']}ms rel63={e1['release_63_ms']}ms "
        f"THD={h1k['thd_pct']:.4f}% IMD={res['imd_2tone_db']:+.1f} dB"
    )


if __name__ == "__main__":
    main()
