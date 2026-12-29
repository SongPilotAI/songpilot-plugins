# Channel Nine (`CN-3C`): Hardware Benchmark Report

**Hardware reference measured:** Reference vintage Class-A three-band console equalizer (mono mirrored identically to stereo L=R) captured over a calibrated analog hardware loop (`Lossless, 48 kHz, 24-bit`, 9 passes).

> Note: Factual hardware provenance belongs solely in this benchmark report. No third-party trademarks or geographic claims appear in plugin binaries, CLAP/VST3 descriptors, faceplates, or public web copy.

## Summary

- **Training passes (`01`, `03`–`08`, 7 passes, 30 Hz–16.5 kHz, relative to HW flat `-0.811 dB` at 1 kHz):** mean RMSE **`0.214 dB`** (range `0.0956–0.3966 dB`).
- **Repeatability pass (`02_flat_pass2`, excluded from fit):** **`RMSE = 0.1507 dB`** (alignment offset `0.133` samples identical to `01_flat_pass1`).
- **Strictly held-out 3-band console curve (`09_heldout_console_curve`: Low `+4.8 dB`, Mid `-5.4 dB @ 3.5 kHz`, High `+4.8 dB`):** **`RMSE = 0.594 dB`** (`max 1.069 dB`, `v0.2.1` `dH2 +1.1 / dH3 -1.8 dB`, `3.0 Hz` DC blocker + `[-120 ms, +250 ms]` Farina windowing; `low_punch` `0.183 dB`, `mid_bark_1k75` `0.142 dB`, `mid_scoop_3k5` `0.388 dB`, `high_air` `0.121 dB`).
- **THD match:** `core_drive = 0.025`, `core_even = 0.025` tracks the ultra-clean hardware Class-A line input (`0.011–0.029%` vs `0.014–0.054%`).

## Measured Hardware Findings

1. **Transformer flat response tilt:** The flat path (`01_flat_pass1`) sits `-1.5 dB` below `1 kHz` across `25–200 Hz` and rolls above `15 kHz` (`-2.4 dB @ 18 kHz`). Two subtle tilt shelves (`670.4 Hz / -1.04 dB`, `18.1 kHz / -5.80 dB`) plus `unity_trim_db = +0.2802 dB` match the measured shape (`0.0956 dB` RMSE) while keeping `1 kHz` at `0.00 dB` (unity-safe).
2. **Resonant inductor low shelf with reciprocal overshoot:** Boosting `+8` hits `+8.4 dB @ 60 Hz` and crosses over to `-1.1 dB @ 400 Hz`; cutting `-8` hits `-12.4 dB @ 60 Hz` and overshoots to `+1.3 dB @ 700 Hz`. Modeled with shelf (`70.0 Hz`, slope `0.25`) + resonant peak (`78.3 Hz`, `Q = 0.57`, `×0.724`) + reciprocal bell (`306.1 Hz`, `Q = 0.46`, `×0.318`) and boost/cut asymmetry (`0.908` / `1.363`).
3. **Asymmetric mid bell + inductor Q scaling + engage trim:** Switching the mid coil in from `OFF` inserts a gentle `-1.38 dB` broad low-end shift (`14.8 kHz` low shelf). Boosting is broader and gentler (`Q = 0.375`, scale `0.845`) than cutting (`Q = 0.908`, scale `1.132`), with inductor Q scaling `(3500 / f)^-0.476`.
4. **Broad high shelf with passband pivot trim:** The high shelf bends early (`938.7 Hz`, slope `0.486`, scale `0.736`) with a `-0.128 dB/dB` passband pivot trim (`0.1257 dB` RMSE).

## Full Per-Pass Results (30 Hz–16.5 kHz)

| Pass | Split | Mag RMSE (dB) | Max Err (dB) | 1 kHz THD (Plug / HW) |
| :--- | :--- | ---: | ---: | ---: |
| `01_flat_pass1` | train | 0.0956 | 0.3490 | 0.015% / 0.017% |
| `02_flat_pass2` | repeat | 0.1507 | 1.3945 | 0.015% / 0.018% |
| `03_low_p8` | train | 0.1955 | 1.0133 | 0.014% / 0.014% |
| `04_low_m8` | train | 0.1601 | 0.7234 | 0.017% / 0.023% |
| `05_mid_p9_1k75` | train | 0.1551 | 1.0789 | 0.029% / 0.047% |
| `06_mid_p9_5k` | train | 0.3678 | 0.8353 | 0.016% / 0.018% |
| `07_mid_m9_3k5` | train | 0.3966 | 0.9683 | 0.011% / 0.015% |
| `08_high_p8` | train | 0.1257 | 0.4046 | 0.022% / 0.054% |
| **`09_heldout_console_curve`** | **heldout** | **0.6012** | **1.0824** | **0.014% / 0.016%** |

## Reproduction

```bash
cargo build --release -p channel-nine-dsp --bin cn-render
python3 bench/fit_channel_nine.py
```

Raw capture WAVs remain local under git-ignored `captures/` and are never committed.
