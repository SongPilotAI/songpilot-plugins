#!/usr/bin/env python3
"""Generate the 28-second 48 kHz / 24-bit stereo compressor characterization reel and manifest.

All audio in this reel is 100% original / mathematically synthesized (CC0),
safe to run through remote hardware and publish for blind A/B comparisons.
"""

from __future__ import annotations

import json
from pathlib import Path

import numpy as np
import soundfile as sf

SR = 48_000
TOTAL_SECONDS = 28.0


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


def smooth_step_envelope(levels_db: list[float], step_s: float, ramp_ms: float = 10.0) -> tuple[np.ndarray, list[dict]]:
    step_n = int(round(step_s * SR))
    ramp_n = int(round(ramp_ms * 0.001 * SR))
    total_n = step_n * len(levels_db)
    env = np.empty(total_n, dtype=np.float64)
    steps: list[dict] = []
    prev_amp = 0.0
    for idx, db in enumerate(levels_db):
        amp = db_to_lin(db)
        s0 = idx * step_n
        s1 = s0 + step_n
        env[s0:s1] = amp
        rn = min(ramp_n, step_n // 4)
        if rn > 0:
            w = 0.5 * (1.0 - np.cos(np.pi * np.arange(rn) / rn))
            env[s0 : s0 + rn] = prev_amp + (amp - prev_amp) * w
        prev_amp = amp
        steps.append({"idx": idx, "peak_db": db, "start_sample": s0, "end_sample": s1})
    # Fade out last 10 ms to zero
    rn = min(ramp_n, step_n // 4)
    if rn > 0:
        w = 0.5 * (1.0 + np.cos(np.pi * np.arange(rn) / rn))
        env[-rn:] *= w
    return env, steps


def env_step_signal(pre_s: float, high_s: float, post_s: float, low_db: float, high_db: float, ramp_ms: float = 0.2) -> tuple[np.ndarray, int, int]:
    pre_n = int(round(pre_s * SR))
    high_n = int(round(high_s * SR))
    post_n = int(round(post_s * SR))
    ramp_n = max(1, int(round(ramp_ms * 0.001 * SR)))
    total_n = pre_n + high_n + post_n

    low_a = db_to_lin(low_db)
    high_a = db_to_lin(high_db)
    env = np.full(total_n, low_a, dtype=np.float64)
    # Linear attack transition
    env[pre_n : pre_n + ramp_n] = np.linspace(low_a, high_a, ramp_n, endpoint=False)
    env[pre_n + ramp_n : pre_n + high_n] = high_a
    # Linear release transition
    rel_idx = pre_n + high_n
    env[rel_idx : rel_idx + ramp_n] = np.linspace(high_a, low_a, ramp_n, endpoint=False)
    env[rel_idx + ramp_n :] = low_a

    # Gentle outer fades so consecutive probes don't click
    fade_n = int(round(0.01 * SR))
    env[:fade_n] *= np.linspace(0.0, 1.0, fade_n)
    env[-fade_n:] *= np.linspace(1.0, 0.0, fade_n)

    t = np.arange(total_n, dtype=np.float64) / SR
    sig = env * np.sin(2.0 * np.pi * 1000.0 * t)
    return sig, pre_n, rel_idx


def dynamic_drum_passage(dur_s: float = 5.0) -> np.ndarray:
    """Synthesize a dynamic stereo drum + bass + synth-rock passage (114 BPM)."""
    n = int(round(dur_s * SR))
    left = np.zeros(n, dtype=np.float64)
    right = np.zeros(n, dtype=np.float64)
    rng = np.random.default_rng(20261229)

    bpm = 114.0
    beat = 60.0 / bpm
    bar = 4.0 * beat

    # Punchy kick drums (sharp click + sub drop)
    kick_beats = [0.0, 1.5, 2.0, 3.0, 4.0, 5.5, 6.0, 7.25, 7.5, 8.0, 9.0]
    for kb in kick_beats:
        t0 = kb * beat
        if t0 >= dur_s:
            continue
        s0 = int(round(t0 * SR))
        slen = min(int(0.32 * SR), n - s0)
        tt = np.arange(slen, dtype=np.float64) / SR
        f_inst = 48.0 + 185.0 * np.exp(-tt * 38.0)
        phase = 2.0 * np.pi * np.cumsum(f_inst) / SR
        body = 0.72 * np.sin(phase) * np.minimum(1.0, tt / 0.0012) * np.exp(-tt * 9.5)
        click = 0.24 * np.sin(2.0 * np.pi * 2400.0 * tt) * np.exp(-tt * 220.0)
        seg = body + click
        left[s0 : s0 + slen] += seg
        right[s0 : s0 + slen] += seg

    # Snare crack with wide stereo room tail
    snare_beats = [1.0, 3.0, 5.0, 7.0, 8.5]
    for sb in snare_beats:
        t0 = sb * beat
        if t0 >= dur_s:
            continue
        s0 = int(round(t0 * SR))
        slen = min(int(0.42 * SR), n - s0)
        tt = np.arange(slen, dtype=np.float64) / SR
        body = 0.40 * np.sin(2.0 * np.pi * 195.0 * tt) * np.exp(-tt * 24.0)
        nl = np.diff(rng.standard_normal(slen), prepend=0.0)
        nr = np.diff(rng.standard_normal(slen), prepend=0.0)
        snap_l = 0.34 * nl * np.exp(-tt * 28.0) + 0.09 * nl * np.exp(-tt * 6.0)
        snap_r = 0.34 * nr * np.exp(-tt * 28.0) + 0.09 * nr * np.exp(-tt * 6.0)
        left[s0 : s0 + slen] += body + snap_l
        right[s0 : s0 + slen] += body + snap_r

    # Dynamic fingered-style bass (E1, G1, A1, B1)
    bass_notes = [(0.0, 41.203), (2.0, 49.0), (4.0, 55.0), (6.0, 49.0), (8.0, 41.203)]
    for b_start, hz in bass_notes:
        t0 = b_start * beat
        if t0 >= dur_s:
            continue
        t1 = min(dur_s, t0 + 1.85 * beat)
        s0, s1 = int(t0 * SR), int(t1 * SR)
        tt = np.arange(s1 - s0, dtype=np.float64) / SR
        env = np.minimum(1.0, tt / 0.008) * np.exp(-tt * 1.1)
        wave = 0.65 * np.sin(2 * np.pi * hz * tt) + 0.28 * np.sin(4 * np.pi * hz * tt) + 0.14 * np.sin(6 * np.pi * hz * tt)
        seg = 0.19 * wave * env
        left[s0:s1] += seg
        right[s0:s1] += seg

    # Vocal-mid stereo synth-rock chord stabs (adds midrange energy + sustain to expose pumping)
    chords = [
        (0.0, min(dur_s, bar), [164.81, 246.94, 329.63, 493.88, 659.25, 987.77]),
        (bar, dur_s, [130.81, 196.00, 261.63, 392.00, 523.25, 783.99]),
    ]
    for t0, t1, freqs in chords:
        if t0 >= dur_s:
            continue
        s0, s1 = int(t0 * SR), int(t1 * SR)
        tt = np.arange(s1 - s0, dtype=np.float64) / SR
        env = cosine_fade(np.ones(s1 - s0, dtype=np.float64), fade_ms=40.0)
        for ci, hz in enumerate(freqs):
            dl = hz * (1.0 - 0.003 * ((ci % 3) - 1))
            dr = hz * (1.0 + 0.003 * ((ci % 3) - 1))
            left[s0:s1] += 0.022 * np.sin(2 * np.pi * dl * tt + ci) * env
            right[s0:s1] += 0.022 * np.sin(2 * np.pi * dr * tt + ci + 0.9) * env

    # Crisp stereo hi-hats (8th notes)
    hat_step = beat * 0.5
    for hi in range(int(dur_s / hat_step)):
        s0 = int(hi * hat_step * SR)
        slen = min(int(0.06 * SR), n - s0)
        if slen <= 0:
            continue
        tt = np.arange(slen, dtype=np.float64) / SR
        accent = 1.0 if hi % 2 == 0 else 0.5
        nl = np.diff(rng.standard_normal(slen), prepend=0.0)
        nr = np.diff(rng.standard_normal(slen), prepend=0.0)
        left[s0 : s0 + slen] += 0.048 * accent * nl * np.exp(-tt * 70.0)
        right[s0 : s0 + slen] += 0.048 * accent * nr * np.exp(-tt * 70.0)

    stereo = np.stack([left, right], axis=1)
    # Normalize so sustained groove sits near -18 dBFS RMS while drum transients punch to ~-2 dBFS peak
    rms = np.sqrt(np.mean(stereo * stereo))
    stereo *= db_to_lin(-18.0) / max(rms, 1e-12)
    peak = np.max(np.abs(stereo))
    if peak > db_to_lin(-2.0):
        stereo *= db_to_lin(-2.0) / peak
    stereo[:, 0] = cosine_fade(stereo[:, 0], fade_ms=35.0)
    stereo[:, 1] = cosine_fade(stereo[:, 1], fade_ms=35.0)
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
        entry: dict = {"start_sample": s0, "end_sample": s1, "start_s": start_s, "duration_s": len(sig) / SR}
        if extra:
            entry.update(extra)
        segments[name] = entry

    def put_stereo(name: str, start_s: float, sig: np.ndarray) -> None:
        s0 = int(round(start_s * SR))
        s1 = s0 + sig.shape[0]
        assert s1 <= total_n, f"{name} overflows reel ({s1} > {total_n})"
        reel[s0:s1, :] = sig
        segments[name] = {"start_sample": s0, "end_sample": s1, "start_s": start_s, "duration_s": sig.shape[0] / SR}

    # 1. Leading sync chirp (0.30 .. 0.55 s) @ -22 dBFS (below threshold)
    put_mono("sync_start", 0.30, log_sweep(500.0, 16_000.0, 0.25, -22.0), {"f0": 500.0, "f1": 16_000.0, "peak_db": -22.0})

    # 2. Transfer staircase (0.80 .. 4.65 s): 11 steps x 0.35 s
    ladder_levels = [-42.0, -38.0, -34.0, -30.0, -26.0, -22.0, -18.0, -14.0, -10.0, -6.0, -2.0]
    ladder_env, ladder_steps = smooth_step_envelope(ladder_levels, step_s=0.35, ramp_ms=10.0)
    t_lad = np.arange(len(ladder_env), dtype=np.float64) / SR
    ladder_sig = ladder_env * np.sin(2.0 * np.pi * 1000.0 * t_lad)
    lad_s0 = int(round(0.80 * SR))
    for st in ladder_steps:
        st["start_sample"] += lad_s0
        st["end_sample"] += lad_s0
    put_mono("transfer_ladder", 0.80, ladder_sig, {"freq_hz": 1000.0, "steps": ladder_steps})

    # 3. Attack/release envelope probes (4.90 .. 9.65 s)
    e1, a1, r1 = env_step_signal(0.30, 0.65, 0.95, -34.0, -4.0, ramp_ms=0.2)
    e1_s0 = int(round(4.90 * SR))
    put_mono("env_step_1", 4.90, e1, {"attack_sample": e1_s0 + a1, "release_sample": e1_s0 + r1, "low_db": -34.0, "high_db": -4.0, "freq_hz": 1000.0})

    e2, a2, r2 = env_step_signal(0.30, 0.65, 0.95, -34.0, -4.0, ramp_ms=0.2)
    e2_s0 = int(round(6.80 * SR))
    put_mono("env_step_2", 6.80, e2, {"attack_sample": e2_s0 + a2, "release_sample": e2_s0 + r2, "low_db": -34.0, "high_db": -4.0, "freq_hz": 1000.0})

    et, at, rt = env_step_signal(0.05, 0.035, 0.865, -34.0, -4.0, ramp_ms=0.2)
    et_s0 = int(round(8.70 * SR))
    put_mono("env_transient", 8.70, et, {"attack_sample": et_s0 + at, "release_sample": et_s0 + rt, "low_db": -34.0, "high_db": -4.0, "freq_hz": 1000.0})

    # 4. Sidechain frequency probes (9.85 .. 12.85 s): 5 x 0.60 s @ -6 dBFS
    sc_freqs = [50.0, 100.0, 400.0, 1000.0, 6000.0]
    t_sc = np.arange(int(round(0.60 * SR)), dtype=np.float64) / SR
    for idx, f_hz in enumerate(sc_freqs):
        st = 9.85 + idx * 0.60
        burst = cosine_fade(db_to_lin(-6.0) * np.sin(2.0 * np.pi * f_hz * t_sc), fade_ms=15.0)
        put_mono(f"sc_{int(f_hz)}", st, burst, {"freq_hz": f_hz, "peak_db": -6.0})

    # 5. Harmonics + 2-tone IMD (13.05 .. 17.85 s): 6 x 0.80 s
    t_h = np.arange(int(round(0.80 * SR)), dtype=np.float64) / SR
    tone_specs = [
        ("tone_100_-18", 13.05, 100.0, -18.0),
        ("tone_100_-6", 13.85, 100.0, -6.0),
        ("tone_1000_-24", 14.65, 1000.0, -24.0),
        ("tone_1000_-12", 15.45, 1000.0, -12.0),
        ("tone_1000_-6", 16.25, 1000.0, -6.0),
    ]
    for name, st, f_hz, peak_db in tone_specs:
        sig = cosine_fade(db_to_lin(peak_db) * np.sin(2.0 * np.pi * f_hz * t_h), fade_ms=20.0)
        put_mono(name, st, sig, {"freq_hz": f_hz, "peak_db": peak_db})

    f_a, f_b = 600.0, 2300.0
    imd = np.sin(2.0 * np.pi * f_a * t_h) + np.sin(2.0 * np.pi * f_b * t_h)
    imd_rms = float(np.sqrt(np.mean(imd * imd)))
    imd *= db_to_lin(-8.0) / imd_rms
    put_mono("imd_2tone", 17.05, cosine_fade(imd, fade_ms=20.0), {"freqs_hz": [f_a, f_b], "rms_db": -8.0})

    # 6. Low-level log sine sweep (18.05 .. 22.05 s) @ -26 dBFS
    put_mono("sweep", 18.05, log_sweep(20.0, 22_000.0, 4.0, -26.0), {"f0": 20.0, "f1": 22_000.0, "peak_db": -26.0})

    # 7. Dynamic stereo drum + bass + synth-rock passage (22.25 .. 27.25 s)
    put_stereo("music_drums", 22.25, dynamic_drum_passage(5.0))

    # 8. Trailing sync chirp (27.45 .. 27.70 s) @ -22 dBFS
    put_mono("sync_end", 27.45, log_sweep(16_000.0, 500.0, 0.25, -22.0), {"f0": 16_000.0, "f1": 500.0, "peak_db": -22.0})

    peak_db = float(20.0 * np.log10(max(float(np.max(np.abs(reel))), 1e-12)))
    assert peak_db <= -1.5, f"Peak too hot: {peak_db:.2f} dBFS"

    wav_path = out_dir / "dry_comp_reel_48k_24b.wav"
    manifest_path = out_dir / "dry_comp_reel_manifest.json"
    sf.write(str(wav_path), reel, SR, subtype="PCM_24")

    manifest = {
        "sample_rate": SR,
        "bit_depth": 24,
        "channels": 2,
        "total_samples": total_n,
        "total_seconds": TOTAL_SECONDS,
        "wav_file": wav_path.name,
        "peak_dbfs": round(peak_db, 3),
        "segments": segments,
    }
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(f"Wrote {wav_path} ({wav_path.stat().st_size} bytes, peak={peak_db:.2f} dBFS)")
    print(f"Wrote {manifest_path}")


if __name__ == "__main__":
    main()
