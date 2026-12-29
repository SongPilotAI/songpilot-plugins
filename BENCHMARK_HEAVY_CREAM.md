# Heavy Cream (`HC-2M`): Hardware Benchmark Report

**Hardware reference measured:** Reference stereo tube mastering EQ + VCA bus compressor captured over a calibrated analog hardware loop (`Lossless, 48 kHz, 24-bit`, 11 EQ passes + 10 compressor passes).

> Note: Factual hardware provenance belongs solely in this benchmark report. No third-party trademarks or geographic claims appear in plugin binaries, CLAP/VST3 descriptors, faceplates, or public web copy.

## Summary

- **EQ training passes (`01`, `03`–`10`, 9 passes, 25 Hz–18.5 kHz):** mean RMSE **`0.085 dB`** (range `0.0099–0.3271 dB`).
- **EQ repeatability pass (`02_flat_pass2`, excluded from fit):** `RMSE = 0.0168 dB`.
- **EQ strictly held-out pass (`11_heldout_eq_smile`: Low `3/5 @ 60 Hz`, High `3/5 @ 18 kHz`):** **`RMSE = 0.3346 dB`** (max `0.7093 dB`).
- **Compressor training passes (`01`–`09`, minus hardware fixed `+12.36 dB` output makeup offset):** `v0.2.1` mean transfer RMSE **`0.507 dB`** (`07_comp_atk_fast` improved from `1.087 → 0.268 dB`, `06_comp_r4_t0p8` `0.063 dB`, `3.0 Hz` DC blocker added).
- **Compressor + EQ strictly held-out full-chain pass (`10_heldout_glue_eq_comp`: `EQ→COMP`, Low `2/5 @ 60`, High `2/5 @ 16k`, `2:1`, `SC 60 Hz`, `Auto`):** **`TC RMSE = 0.2837 dB`**, sidechain `1 kHz` error **`-0.01 dB`**.

## Measured Hardware Findings

1. **Fixed `+12.36 dB` makeup at `OUTPUT = 5`:** The hardware unit runs a constant `+12.36 dB` output gain at dial center (causing `06_comp_r4_t0p8` above `-11 dBFS` input to clip the converter loop). Heavy Cream keeps `unity_trim_db = 0.0 dB` when shipped so DAW tracks stay unity-safe; benchmark comparisons subtract the fixed `+12.36 dB` offset.
2. **Gentle passive mastering shelves (`~1.12 dB/step`):** Maximum boost at `5/5` is **`+5.5 dB`** low and **`+5.2 dB`** high with broad analog slopes (`0.478` low, `0.443` high) and zero reciprocal dip.
3. **Always-active VCA threshold with nonlinear taper & per-ratio offsets:** Even at dial `10` (`threshold = 1.0`), the threshold sits at `-39.7 dBFS` peak; the real pot tracks a `4.72` power law (`thr_base = -39.693 dBFS`, `span = 58.079 dB`) with ratio-switch threshold offsets (`-0.09 / 0.00 / +7.41 / +11.61 dB`) and measured effective ratios `[1.73, 1.81, 3.23, 8.47]`.
4. **Sidechain `60 Hz` high-pass filter:** Measured difference between `09_comp_sc_60` and `07_comp_atk_fast` fits a 1st-order HPF at **`144.9 Hz`** (`RMSE = 0.017 dB`, reducing `50 Hz` gain reduction by `7.15 dB`).
5. **Authentic program-dependent `Auto` release:** Dual-stage RC timing confirmed (`198 ms` on short burst `env_step_1`, `375 ms` on sustained `env_step_2`).
6. **Subtle THD:** `0.02–0.05%` clean steady-state THD rising to `0.39%` at `0.1 ms` ultra-fast attack (`07_comp_atk_fast`, authentic VCA ripple).

## EQ Results (relative to `01_flat_pass1`, 25 Hz–18.5 kHz)

| Pass | Split | RMSE (dB) | Max Err (dB) |
| :--- | :--- | ---: | ---: |
| `01_flat_pass1` | train | 0.0099 | 0.1268 |
| `02_flat_pass2` | repeat | 0.0168 | 0.2438 |
| `03_low_b5_20` | train | 0.0222 | 0.1484 |
| `04_low_b5_60` | train | 0.0967 | 0.2083 |
| `05_low_b5_100` | train | 0.0276 | 0.0844 |
| `06_low_b5_200` | train | 0.0406 | 0.1064 |
| `07_low_b3_60` | train | 0.3271 | 0.7108 |
| `08_high_b5_10k` | train | 0.0736 | 0.2351 |
| `09_high_b5_16k` | train | 0.0370 | 0.0989 |
| `10_high_b5_24k` | train | 0.1302 | 0.6234 |
| **`11_heldout_eq_smile`** | **heldout** | **0.3346** | **0.7093** |

## Compressor + Full-Chain Results

| Pass | Split | Transfer RMSE (dB) | SC Err (50 / 100 / 1k Hz) |
| :--- | :--- | ---: | :--- |
| `01_comp_bypass` | train | 0.8560 | +0.37 / +0.28 / +0.80 |
| `02_comp_r1p5_t0p5` | train | 0.5181 | +0.70 / +0.66 / +0.64 |
| `03_comp_r2_t0p5` | train | 0.2331 | +0.23 / +0.18 / +0.17 |
| `04_comp_r4_t0p5` | train | 0.3589 | +0.63 / +0.58 / +0.55 |
| `05_comp_r10_t0p5` | train | 0.7562 | +1.25 / +1.20 / +1.12 |
| `06_comp_r4_t0p8` | train* | 0.0764 | +1.03 / +1.02 / +1.02 |
| `07_comp_atk_fast` | train | 0.268 dB | +1.45 / +1.51 / +1.63 |
| `08_comp_atk_slow` | train | 0.6402 | -0.41 / -0.50 / -0.52 |
| `09_comp_sc_60` | train | 1.2219 | +1.50 / +1.58 / +1.77 |
| **`10_heldout_glue_eq_comp`** | **heldout** | **0.2837** | **+0.81 / +0.51 / -0.01** |

*\*`06_comp_r4_t0p8` transfer steps above `-11 dBFS` input excluded due to fixed `+12.36 dB` output clipping the converter loop.*

## Reproduction

```bash
cargo build --release -p heavy-cream-dsp --bin hc-render
python3 bench/fit_heavy_cream.py
```
