# Short Fuse (`SF-FL`): Hardware Benchmark Report

**Hardware reference measured:** Reference dual-channel FET limiting amplifier (stereo-linked) captured over a calibrated analog hardware loop (`Lossless, 48 kHz, 24-bit`, 11 passes).

> Note: Factual hardware provenance belongs solely in this benchmark report. No third-party trademarks or geographic claims appear in plugin binaries, CLAP/VST3 descriptors, faceplates, or public web copy.

## Summary

- **Training passes (`01`–`10`, 10 passes):** mean transfer-curve RMSE **`0.352 dB`** (range `0.0405–0.8496 dB`).
- **ALL-buttons slam (`06_all_buttons_slam`):** **`TC RMSE = 0.4732 dB`**, `1 kHz` THD **`0.836%` vs `0.721%`** hardware.
- **Strictly held-out pass (`11_heldout_vocal_fet`):** **`TC RMSE = 0.792 dB`** (`max 1.297 dB`), `v0.2.1` `dH3 -0.3 dB` (`ratio_8` `0.186 dB`, `ratio_20` `0.053 dB`, `detonate_slam` `0.516 dB`, `3.0 Hz` DC blocker added).
- **Monotone FET ratio ladder:** `[1.0, 7.30, 19.56, 30.07, 32.79, 47.98]` with hardware-calibrated thresholds `[0.0, -24.90, -21.77, -21.05, -19.71, -17.48] dBFS` peak and sharp `0.5 dB` knee.

## Measured Hardware Findings

1. **Steeper-than-printed feedback FET slopes:** As on classic FET limiting amplifiers, faceplate ratio labels (`4, 8, 12, 20`) act as progressively steeper feedback-limiting curves (`8.6:1 / 16.7:1 / 26.9:1 / 57.1:1` raw high-level slope; `7.3 / 19.6 / 30.1 / 32.8 / 48.0` jointly fitted with `in_span = 46.90 dB`, `out_span = 36.79 dB`).
2. **All-buttons slam (`06_all_buttons_slam`):** Engages `+1.0 dB` extra pre-threshold level, brickwall limiting (`47.98:1`), faster `42 ms` slam release recovery, and elevated `0.72%` harmonic coloration (`all_mode_drive_boost = 2.4`).
3. **Insertion pad & attack/release:** `1:1` unity sits at `-2.497 dB`; slow vs fast attack spans `att90 = 10.0 ms -> 1.0 ms`.

## Full Per-Pass Results

| Pass | Split | Transfer RMSE (dB) | 1 kHz THD (Plug / HW) |
| :--- | :--- | ---: | ---: |
| `01_r1_unity` | train | 0.3106 | 0.634% / 0.399% |
| `02_r4_in5_out5` | train | 0.3939 | 0.186% / 0.128% |
| `03_r8_in5_out5` | train | 0.1951 | 0.226% / 0.164% |
| `04_r12_in5_out5` | train | 0.0405 | 0.239% / 0.187% |
| `05_r20_in5_out5` | train | 0.0602 | 0.275% / 0.253% |
| `06_all_buttons_slam` | train | 0.4732 | 0.836% / 0.721% |
| `07_r4_in7_out4` | train | 0.8496 | 0.215% / 0.667% |
| `08_r4_atk_slow` | train | 0.2630 | 0.203% / 0.310% |
| `09_r4_atk_fast` | train | 0.2667 | 0.200% / 0.312% |
| `10_r4_rel_slow` | train | 0.6685 | 0.190% / 0.304% |
| **`11_heldout_vocal_fet`** | **heldout** | **0.7826** | **0.211% / 0.371%** |

## Reproduction

```bash
cargo build --release -p short-fuse-dsp --bin sf-render
python3 bench/fit_short_fuse.py
```
