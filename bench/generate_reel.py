#!/usr/bin/env python3
"""Generate the 25-second 48 kHz / 24-bit stereo characterization reel and manifest.

All audio in this reel is 100% original / mathematically synthesized (CC0),
safe to run through remote hardware and publish for blind A/B comparisons.
"""

from __future__ import annotations

import json
from pathlib import Path

import numpy as np
import soundfile as sf

SR = 48_000
TOTAL_SECONDS = 25.0


def cosine_fade(sig: np.ndarray, fade_ms: float = 15.0) -> np.ndarray:
    n = min(int(SR * fade_ms * 0.001), len(sig) // 4)
    if n <= 0:
        return sig
    env = np.ones(len(sig), dtype=np.float64)
    ramp = 0.5 * (1.0 - np.cos(np.pi * np.arange(n) / n))
    env[:n] = ramp
    env[-n:] = ramp[::-1]
    return sig * env


def db_to_lin(db: float) -> float:
    return 10.0 ** (db / 20.0)


def log_sweep(f0: float, f1: float, dur_s: float, peak_db: float) -> np.ndarray:
    n = int(round(dur_s * SR))
    t = np.arange(n, dtype=np.float64) / SR
    k = np.log(f1 / f0) / dur_s
    phase = 2.0 * np.pi * f0 * (np.exp(k * t) - 1.0) / k
    sig = db_to_lin(peak_db) * np.sin(phase)
    return cosine_fade(sig, fade_ms=20.0)


def multitone(dur_s: float, rms_db: float) -> tuple[np.ndarray, list[float]]:
    n = int(round(dur_s * SR))
    t = np.arange(n, dtype=np.float64) / SR
    # 32 prime-ish non-harmonic bin centers spanning 31 Hz .. 18.5 kHz
    raw_freqs = np.geomspace(31.0, 18_500.0, 32)
    freqs = []
    for f in raw_freqs:
        # Snap to exact odd FFT bins so periodic spectral lines have zero leakage
        k = int(round(f * n / SR))
        if k % 2 == 0:
            k += 1
        freqs.append(k * SR / n)
    # Schroeder phases to keep crest factor reasonable
    sig = np.zeros(n, dtype=np.float64)
    m = len(freqs)
    for idx, f in enumerate(freqs):
        phi = -np.pi * idx * (idx - 1) / m
        sig += np.sin(2.0 * np.pi * f * t + phi)
    rms = np.sqrt(np.mean(sig * sig))
    sig *= db_to_lin(rms_db) / rms
    peak = np.max(np.abs(sig))
    if peak > 0.7:
        sig *= 0.7 / peak
    return cosine_fade(sig, fade_ms=25.0), freqs


def musical_passage(dur_s: float = 4.5) -> np.ndarray:
    """Synthesize a clean stereo mastering-style musical clip (bass, drums, pad, shimmer)."""
    n = int(round(dur_s * SR))
    t = np.arange(n, dtype=np.float64) / SR
    left = np.zeros(n, dtype=np.float64)
    right = np.zeros(n, dtype=np.float64)
    rng = np.random.default_rng(20261228)

    bpm = 112.0
    beat = 60.0 / bpm
    bar = 4.0 * beat

    # Warm sub + electric-style bass line (E1, G1, A1, B1)
    bass_notes = [(0.0, 55.0), (1.0, 49.0), (2.0, 41.203), (3.0, 49.0)]
    for idx, (b_start, hz) in enumerate(bass_notes):
        t0 = b_start * beat * 2.0
        if t0 >= dur_s:
            continue
        t1 = min(dur_s, t0 + 1.9 * beat)
        s0, s1 = int(t0 * SR), int(t1 * SR)
        tt = np.arange(s1 - s0, dtype=np.float64) / SR
        env = np.minimum(1.0, tt / 0.015) * np.exp(-tt * 0.75)
        wave = 0.65 * np.sin(2 * np.pi * hz * tt) + 0.25 * np.sin(4 * np.pi * hz * tt) + 0.1 * np.sin(6 * np.pi * hz * tt)
        seg = 0.26 * wave * env
        left[s0:s1] += seg
        right[s0:s1] += seg

    # Punchy kick & crisp snare hits
    kicks = [i * beat for i in range(int(dur_s / beat) + 1)]
    for kt in kicks:
        s0 = int(kt * SR)
        slen = min(int(0.28 * SR), n - s0)
        if slen <= 0:
            continue
        tt = np.arange(slen, dtype=np.float64) / SR
        f_inst = 46.0 + 140.0 * np.exp(-tt * 28.0)
        phase = 2.0 * np.pi * np.cumsum(f_inst) / SR
        env = np.minimum(1.0, tt / 0.002) * np.exp(-tt * 10.5)
        seg = 0.34 * np.sin(phase) * env
        left[s0 : s0 + slen] += seg
        right[s0 : s0 + slen] += seg

    snares = [(1 + 2 * i) * beat for i in range(int(dur_s / (2 * beat)) + 1)]
    for st in snares:
        s0 = int(st * SR)
        slen = min(int(0.22 * SR), n - s0)
        if slen <= 0:
            continue
        tt = np.arange(slen, dtype=np.float64) / SR
        body = 0.16 * np.sin(2 * np.pi * 188.0 * tt) * np.exp(-tt * 22.0)
        noise = rng.standard_normal(slen)
        # simple HF emphasis
        noise_hp = np.diff(noise, prepend=0.0)
        wire = 0.12 * noise_hp * np.exp(-tt * 18.0)
        left[s0 : s0 + slen] += body + wire * 0.95
        right[s0 : s0 + slen] += body + wire * 1.05

    # Wide harmonic chord pad (E minor 9 -> C major 7)
    chords = [
        (0.0, min(dur_s, bar), [164.81, 196.00, 246.94, 293.66, 369.99, 659.25]),
        (bar, dur_s, [130.81, 164.81, 196.00, 246.94, 329.63, 783.99]),
    ]
    for t0, t1, freqs in chords:
        if t0 >= dur_s:
            continue
        s0, s1 = int(t0 * SR), int(t1 * SR)
        tt = np.arange(s1 - s0, dtype=np.float64) / SR
        env = cosine_fade(np.ones(s1 - s0, dtype=np.float64), fade_ms=90.0)
        for ci, hz in enumerate(freqs):
            det_l = hz * (1.0 - 0.0025 * ((ci % 3) - 1))
            det_r = hz * (1.0 + 0.0025 * ((ci % 3) - 1))
            for h_idx, h_amp in ((1, 0.5), (2, 0.25), (3, 0.12), (4, 0.06)):
                if h_idx * hz > 14_000.0:
                    continue
                left[s0:s1] += 0.025 * h_amp * np.sin(2 * np.pi * h_idx * det_l * tt + ci) * env
                right[s0:s1] += 0.025 * h_amp * np.sin(2 * np.pi * h_idx * det_r * tt + ci + 0.7) * env

    # Gentle stereo air / shaker texture
    hat_step = beat * 0.5
    for hi in range(int(dur_s / hat_step)):
        s0 = int(hi * hat_step * SR)
        slen = min(int(0.055 * SR), n - s0)
        if slen <= 0:
            continue
        tt = np.arange(slen, dtype=np.float64) / SR
        accent = 1.0 if hi % 2 == 0 else 0.55
        n_l = np.diff(rng.standard_normal(slen), prepend=0.0)
        n_r = np.diff(rng.standard_normal(slen), prepend=0.0)
        env = np.exp(-tt * 75.0)
        left[s0 : s0 + slen] += 0.032 * accent * n_l * env
        right[s0 : s0 + slen] += 0.032 * accent * n_r * env

    stereo = np.stack([left, right], axis=1)
    rms = np.sqrt(np.mean(stereo * stereo))
    stereo *= db_to_lin(-18.0) / max(rms, 1e-12)
    peak = np.max(np.abs(stereo))
    if peak > db_to_lin(-3.0):
        stereo *= db_to_lin(-3.0) / peak
    stereo[:, 0] = cosine_fade(stereo[:, 0], fade_ms=40.0)
    stereo[:, 1] = cosine_fade(stereo[:, 1], fade_ms=40.0)
    return stereo


def main() -> None:
    out_dir = Path(__file__).resolve().parent.parent / "captures"
    out_dir.mkdir(parents=True, exist_ok=True)

    total_n = int(round(TOTAL_SECONDS * SR))
    reel = np.zeros((total_n, 2), dtype=np.float64)
    segments: dict[str, dict] = {}

    def put_mono(name: str, start_s: float, sig: np.ndarray, extra: dict | None = None) -> None:
        s0 = int(round(start_s * SR))
        s1 = s0 + len(sig)
        assert s1 <= total_n, f"{name} overflows reel ({s1} > {total_n})"
        reel[s0:s1, 0] = sig
        reel[s0:s1, 1] = sig
        entry = {"start_sample": s0, "end_sample": s1, "start_s": start_s, "duration_s": len(sig) / SR}
        if extra:
            entry.update(extra)
        segments[name] = entry

    def put_stereo(name: str, start_s: float, sig: np.ndarray) -> None:
        s0 = int(round(start_s * SR))
        s1 = s0 + sig.shape[0]
        assert s1 <= total_n, f"{name} overflows reel ({s1} > {total_n})"
        reel[s0:s1, :] = sig
        segments[name] = {"start_sample": s0, "end_sample": s1, "start_s": start_s, "duration_s": sig.shape[0] / SR}

    # 1. Leading sync chirp (0.50 .. 0.75 s)
    put_mono("sync_start", 0.50, log_sweep(500.0, 16_000.0, 0.25, -12.0), {"f0": 500.0, "f1": 16_000.0})

    # 2. Log sine sweep for magnitude & phase (1.50 .. 9.50 s)
    put_mono("sweep", 1.50, log_sweep(20.0, 22_000.0, 8.0, -18.0), {"f0": 20.0, "f1": 22_000.0})

    # 3. 32-tone non-harmonic multitone (9.50 .. 13.50 s)
    mt, mt_freqs = multitone(4.0, -14.0)
    put_mono("multitone", 9.50, mt, {"freqs_hz": [round(f, 3) for f in mt_freqs]})

    # 4. Pure harmonic tones: 100 Hz and 1 kHz at -24, -12, -6 dBFS (13.50 .. 19.50 s)
    tone_specs = [
        ("tone_100_-24", 13.50, 100.0, -24.0),
        ("tone_100_-12", 14.50, 100.0, -12.0),
        ("tone_100_-6", 15.50, 100.0, -6.0),
        ("tone_1000_-24", 16.50, 1000.0, -24.0),
        ("tone_1000_-12", 17.50, 1000.0, -12.0),
        ("tone_1000_-6", 18.50, 1000.0, -6.0),
    ]
    t_1s = np.arange(SR, dtype=np.float64) / SR
    for name, st, freq, peak_db in tone_specs:
        tone = cosine_fade(db_to_lin(peak_db) * np.sin(2.0 * np.pi * freq * t_1s), fade_ms=20.0)
        put_mono(name, st, tone, {"freq_hz": freq, "peak_db": peak_db})

    # 5. Original synthesized musical clip (19.50 .. 24.00 s)
    put_stereo("music", 19.50, musical_passage(4.5))

    # 6. Trailing sync chirp (downward so orthogonal to sync_start, 24.20 .. 24.45 s)
    put_mono("sync_end", 24.20, log_sweep(16_000.0, 500.0, 0.25, -12.0), {"f0": 16_000.0, "f1": 500.0})

    wav_path = out_dir / "dry_reel_48k_24b.wav"
    manifest_path = out_dir / "dry_reel_manifest.json"
    sf.write(str(wav_path), reel, SR, subtype="PCM_24")

    manifest = {
        "sample_rate": SR,
        "bit_depth": 24,
        "channels": 2,
        "total_samples": total_n,
        "total_seconds": TOTAL_SECONDS,
        "wav_file": wav_path.name,
        "segments": segments,
    }
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(f"Wrote {wav_path} ({wav_path.stat().st_size} bytes)")
    print(f"Wrote {manifest_path}")


if __name__ == "__main__":
    main()
