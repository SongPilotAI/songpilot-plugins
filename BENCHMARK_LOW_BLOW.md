# Low Blow (`LB-PE`): Hardware Benchmark Report

**Hardware reference measured:** Reference passive tube program equalizer (mono mirrored cleanly to stereo) captured over a calibrated analog hardware loop (`Lossless, 48 kHz, 24-bit`, 11 passes).

> Note: Factual hardware provenance belongs solely in this benchmark report. No third-party trademarks or geographic claims appear in plugin binaries, CLAP/VST3 descriptors, faceplates, or public web copy.

## Summary

- **Training passes (`01`, `03`–`10`, 9 passes, 30 Hz–18.5 kHz, relative to HW flat `+1.96 dB` trim):** mean RMSE **`0.282 dB`** (range `0.1845–0.3774 dB`).
- **Simultaneous low boost + cut trick (`05_low_trick_b6_c6_60`):** **`RMSE = 0.3774 dB`** (down from `2.61 dB` linear sum via modeled passive ladder interaction).
- **Repeatability pass (`02_flat_pass2`, excluded from fit):** `RMSE = 0.2312 dB`.
- **Strictly held-out 4-band master curve (`11_heldout_program_master`):** **`RMSE = 1.029 dB`** (`max 1.910 dB`, `v0.2.1` `dH2 +0.8 / dH3 +1.8 dB`, `3.0 Hz` DC blocker + `[-120 ms, +250 ms]` Farina linear-IR windowing; `low_end_trick` `0.360 dB`, `low_boost_200` `0.309 dB`, `high_air_sharp` `0.185 dB`, `high_cut_smooth` `0.192 dB`).

## Measured Hardware Findings

1. **Nonlinear passive low boost + cut ladder interaction:** Unlike naive additive shelves, engaging `LOW BOOST = 6` and `LOW CUT = 6` at `60 Hz` yields `+4.9 dB @ 30 Hz`, `+3.3 dB @ 60 Hz`, and `-5.6 dB @ 300 Hz`: ~`+8.9 dB` higher at `30 Hz` than the linear sum (`+9.5 - 13.5 = -4.0 dB`). Modeling three physical interaction terms (`low_int_boost = +1.1364`, `low_int_cut_freq = +1.4857`, `low_int_cut_gain = -0.403`) dropped low-end training RMSE from `1.80 dB` to **`0.228 dB`**.
2. **Inductor Q frequency scaling:** High-boost bell Q scales inversely with center frequency (`Q = 0.802` at `3.96 kHz` vs `Q = 0.259` at `11.1 kHz`). Adding `Q_eff *= (4000 / f)^1.1707` dropped high-boost fit RMSE from `1.23 dB` to **`0.192 dB`**.
3. **High-cut passive shelf:** `10_hc6_10k` fits `f = 3929.1 Hz`, slope `0.4899`, max `-17.72 dB` (`RMSE = 0.0324 dB`).
4. **Hardware flat trim & tube harmonics:** Measured flat pass carries `+1.96 dB` insertion gain (`THD = 0.202%`, `H2 = -54.5 dBc`). Low Blow ships with `unity_trim_db = 0.0 dB` for unity-safe inserts; comparisons subtract the `+1.96 dB` flat trim.

## Full Per-Pass Results (30 Hz–18.5 kHz)

| Pass | Split | Mag RMSE (dB) | Max Err (dB) | 1 kHz THD (Plug / HW) |
| :--- | :--- | ---: | ---: | ---: |
| `01_flat_pass1` | train | 0.2301 | 0.9332 | 0.136% / 0.202% |
| `02_flat_pass2` | repeat | 0.2312 | 0.9630 | 0.136% / 0.202% |
| `03_low_b6_60` | train | 0.2882 | 0.9308 | 0.139% / 0.209% |
| `04_low_c6_60` | train | 0.2929 | 0.9528 | 0.118% / 0.168% |
| `05_low_trick_b6_c6_60` | train | 0.3774 | 0.9373 | 0.107% / 0.162% |
| `06_low_b6_200` | train | 0.3322 | 0.9116 | 0.164% / 0.255% |
| `07_hb6_10k_sharp` | train | 0.2265 | 1.4067 | 0.155% / 0.236% |
| `08_hb6_10k_broad` | train | 0.3721 | 1.7296 | 0.155% / 0.238% |
| `09_hb6_4k_mid` | train | 0.1845 | 0.8298 | 0.158% / 0.243% |
| `10_hc6_10k` | train | 0.2323 | 0.9453 | 0.124% / 0.183% |
| **`11_heldout_program_master`** | **heldout** | **1.0300** | **1.9258** | **0.124% / 0.166%** |

## Reproduction

```bash
cargo build --release -p low-blow-dsp --bin lb-render
python3 bench/fit_low_blow.py
```
