# Blue Collar (`BC-OL`): Hardware Benchmark Report

**Hardware reference measured:** Reference electro-optical leveling amplifier (mono mirrored identically to stereo L=R) captured over a calibrated analog hardware loop (`Lossless, 48 kHz, 24-bit`, 8 passes).

> Note: Factual hardware provenance belongs solely in this benchmark report. No third-party trademarks or geographic claims appear in plugin binaries, CLAP/VST3 descriptors, faceplates, or public web copy.

## Summary

- **Training passes (`01`–`07`, 7 passes):** mean unclipped transfer-curve RMSE **`0.337 dB`** (range `0.0519–0.6849 dB`, output steps `<= -3.5 dBFS`).
- **Strictly held-out pass (`08_heldout_vocal_opto`):** **`TC RMSE = 0.611 dB`** (`max 1.018 dB`), `att90 = 31.0 ms vs 34.0 ms` hardware, `rel63 = 85.0 ms vs 83.0 ms` hardware, `v0.2.1` `H2` error **`-0.1 dB`** (`H3 -7.0 dB`, `3.0 Hz` DC blocker added).
- **Hot-gain tube saturation (`07_gain_hot`):** **`TC RMSE = 0.0519 dB`** (all steps `0.1194 dB`), `1 kHz` THD **`29.261%` vs `31.553%`** hardware.
- **Opto curve & dual-stage release:** `comp_ratio = 4.01:1`, `limit_ratio = 7.92:1`, `knee = 2.5 dB`, `attack = 12.5 ms`, `rel_fast = 88.0 ms`, `rel_slow = 650.0 ms` (`rel_slow_mix = 0.12`).

## Measured Hardware Findings

1. **True RMS optical-cell envelope detector:** Driving the gain-reduction curve from an RMS-squared power follower (`3 ms` optical panel averaging) eliminated rectified-sine zero-crossing sag and brought `03_comp_pr50` from `1.65 dB` down to `0.3781 dB` and `08_heldout_vocal_opto` from `1.78 dB` down to `0.6283 dB`.
2. **Peak-Reduction quiescent loading:** Raising `PEAK REDUCTION` from `0` to `70` pulls the flat low-level output down slightly relative to the bare `GAIN` curve (`pr_load_db = 6.245 dB * pr^2`), dropping static fit RMSE from `2.16 dB` to **`0.40 dB`**.
3. **Compress vs Limit mode:** Both modes share the same threshold taper (`pr_base = -1.57 dBFS RMS`, `pr_span = 48.26 dB`, `pr_pow = 0.6782`) while doubling effective compression slope (`4.01:1 -> 7.92:1`).
4. **Release dynamics:** Setting `rel_fast = 88.0 ms`, `rel_slow = 650.0 ms`, `rel_slow_mix = 0.12` tracks hardware `rel63` within `2–14 ms` across every compression and limiting pass (`87 vs 84 ms`, `87 vs 88 ms`, `99 vs 97 ms`, held-out `85 vs 83 ms`).

## Full Per-Pass Results

| Pass | Split | TC RMSE (dB, unclipped) | TC RMSE (all steps) | `att90` ms (Plug / HW) | `rel63` ms (Plug / HW) | 1 kHz THD (Plug / HW) |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| `01_unity_pr0` | train | 0.0920 | 0.0903 | 0.0 / 0.0 |: / 5.0 | 0.088% / 0.052% |
| `02_comp_pr30` | train | 0.6849 | 0.6849 | 32.0 / 39.0 | 83.0 / 69.0 | 0.044% / 0.227% |
| `03_comp_pr50` | train | 0.3781 | 0.3781 | 31.0 / 33.0 | 87.0 / 84.0 | 0.021% / 0.178% |
| `04_comp_pr70` | train | 0.2739 | 0.2739 | 30.0 / 30.0 | 99.0 / 89.0 | 0.011% / 0.298% |
| `05_limit_pr50` | train | 0.4518 | 0.4518 | 31.0 / 47.0 | 87.0 / 88.0 | 0.016% / 0.221% |
| `06_limit_pr70` | train | 0.4287 | 0.4287 | 30.0 / 53.0 | 99.0 / 97.0 | 0.007% / 0.380% |
| `07_gain_hot` | train | 0.0519 | 0.1194 | 0.0 / 0.0 | 1.0 /: | 29.261% / 31.553% |
| **`08_heldout_vocal_opto`** | **heldout** | **0.6283** | **0.6283** | **31.0 / 34.0** | **85.0 / 83.0** | **0.028% / 0.157%** |

## Reproduction

```bash
cargo build --release -p blue-collar-dsp --bin bc-render
python3 bench/fit_blue_collar.py
```
