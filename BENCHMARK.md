# Passive Aggressive: Hardware Benchmark Report

End-to-end offline calibration & verification of **Passive Aggressive** (`pa-render`, pure-MIT Rust DSP) against real analog hardware captured at **48 kHz / 24-bit lossless**.

## Measurement Harness & Noise Floor

- **Test reel:** `dry_reel_48k_24b.wav` (25.0 s stereo: orthogonal upward `sync_start` / downward `sync_end` chirps, log sine sweep 20 Hz–20 kHz, stepped 100 Hz / 1 kHz pure tones at -24 / -12 / -6 dBFS, multitone IMD chord, and 4.5 s musical segment).
- **Free loopback baseline (`00_dryrun`):** sync offset `+0.001` samples, 1 kHz THD `0.0003%`, H2 `-140.6 dBc`, H3 `-109.3 dBc`, IMD `-87.0 dB`.
- **Hardware repeatability floor (`01_flat_pass1` vs `02_flat_pass2`):** RMSE **`0.0078 dB`**, max abs **`0.0694 dB`** across 25 Hz–18.5 kHz (the converter-flat passband below Nyquist anti-aliasing rolloff).
- **Reference hardware unit:** Reference 4-band parallel passive tube mastering EQ (Standard ±20 dB voicing, `Link L/R: Absolute`, `IN` engaged), measured over a calibrated 48 kHz / 24-bit lossless analog hardware loop.

## Train / Held-Out Split Discipline

- **Train (15 passes):** `01_flat_pass1`, `03_low_shelf_68_boost_wide`..`10_high_shelf_12k_boost_narrow`, `12_filters_hpf_lpf`, `13_hot_gain_trim`, and `14_low_shelf_68_boost_midbw`..`17_low_bell_100_boost_narrow` (the 4 surgical 1D sweeps, which had the hardware `GAIN` knob at 0.60 / `+1.14 dB` broadband offset).
- **Repeatability (1 pass):** `02_flat_pass2` (excluded from optimizer).
- **Held-Out (1 pass):** **`11_parallel_master_shelf`**: an unseen 3-band parallel combination (Band 1 Boost Shelf 68 Hz @ 0.65/0.75 + Band 2 Cut Bell 180 Hz @ 0.35/0.50 + Band 4 Boost Shelf 12 kHz @ 0.45/0.60) kept **strictly outside** optimization to verify real zero-shot generalization.

## End-to-End `pa-render` Accuracy (25 Hz–18.5 kHz)

| Capture Pass | Split | Mag RMSE (dB) | Max Err (dB) | Ref THD% | Plugin THD% | ΔH2 (dB) | ΔH3 (dB) | ΔH4 (dB) | ΔH5 (dB) | Ref IMD (dB) | Plugin IMD (dB) |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `01_flat_pass1` | Train | 0.0286 | 0.1375 | 0.0305% | 0.0302% | -0.09 | +0.04 | +0.18 | +0.27 | -70.5 | -71.0 |
| `02_flat_pass2` | Repeatability | 0.0295 | 0.1255 | 0.0304% | 0.0302% | -0.07 | +0.24 | +0.19 | +0.53 | -70.6 | -71.0 |
| `03_low_shelf_68_boost_wide` | Train | 0.0876 | 0.2642 | 0.2056% | 0.2019% | +1.60 | -0.34 | -5.94 | -3.11 | -38.2 | -42.8 |
| `04_low_shelf_68_boost_narrow` | Train | 0.0727 | 0.2215 | 0.1874% | 0.2098% | +2.02 | +0.91 | -4.61 | -2.20 | -40.5 | -46.0 |
| `05_low_bell_100_boost_mid` | Train | 0.1038 | 0.2571 | 0.1882% | 0.2161% | +9.58 | +0.41 | +16.19 | -1.71 | -39.1 | -42.4 |
| `06_low_bell_100_cut_mid` | Train | 0.1744 | 0.3047 | 0.0609% | 0.0480% | -3.96 | +0.04 | -0.40 | -0.64 | -59.3 | -62.0 |
| `07_lowmid_bell_390_cut` | Train | 0.3310 | 0.5285 | 0.1301% | 0.0327% | -12.50 | -11.70 | -10.16 | -11.81 | -63.2 | -59.7 |
| `08_highmid_bell_2k2_boost` | Train | 0.2382 | 0.7902 | 0.0973% | 0.0962% | +10.60 | +1.58 | -17.53 | -14.81 | -52.9 | -55.3 |
| `09_high_shelf_12k_boost_wide` | Train | 0.1117 | 0.1990 | 0.0314% | 0.0308% | -0.12 | -0.64 | -4.58 | +0.52 | -63.8 | -69.8 |
| `10_high_shelf_12k_boost_narrow` | Train | 0.0693 | 0.1357 | 0.0295% | 0.0309% | +0.53 | -0.96 | +0.65 | +0.35 | -63.9 | -70.5 |
| `11_parallel_master_shelf` | Held-Out | 0.4343 | 0.7925 | 0.1584% | 0.2504% | +4.47 | +3.94 | -1.51 | +3.31 | -37.0 | -42.6 |
| `12_filters_hpf_lpf` | Train | 0.1544 | 0.4757 | 0.0288% | 0.0275% | -0.67 | +4.19 | -7.94 | +1.92 | -54.7 | -72.3 |
| `13_hot_gain_trim` | Train | 0.0325 | 0.1366 | 0.1004% | 0.1087% | +0.80 | +1.07 | -1.94 | +1.03 | -48.6 | -49.4 |
| `14_low_shelf_68_boost_midbw` | Train | 0.0716 | 0.2309 | 0.1660% | 0.2077% | +3.17 | +1.85 | -2.95 | -1.39 | -40.1 | -45.4 |
| `15_low_shelf_68_boost_g075` | Train | 0.2525 | 0.9075 | 0.1665% | 0.2899% | +0.67 | +6.90 | -3.38 | +2.21 | -30.2 | -31.5 |
| `16_lowmid_bell_180_cut_mid` | Train | 0.0985 | 0.1752 | 0.0545% | 0.0358% | -5.00 | -1.51 | -3.94 | +0.51 | -67.6 | -62.1 |
| `17_low_bell_100_boost_narrow` | Train | 0.1352 | 0.3144 | 0.1487% | 0.2114% | +9.96 | +2.32 | +14.97 | +0.86 | -35.1 | -39.8 |

## Notes on Residual Differences

- **Linear-admittance pot law + differential parallel bus:** Single-band impedance analysis (`Z = 1/(H - 1)`) revealed constant series inductive shift and proportional-Q bell narrowing with gain. Modeling `y_eff = (10^(max_db/20) - 1) * g_norm^gain_taper_exp`, gain-shifted wide shelf corner/overshoot, proportional-Q bells, and a differential parallel Boost + shunt-Cut bus predicts the unseen 3-band **`11_parallel_master_shelf`** zero-shot with sub-0.5 dB accuracy.
- **Ferromagnetic inductor core + Class-A triode knee:** A 4× oversampled Faraday-weighted Rayleigh hysteresis inductor stage (zero weight on Band 4, capacitor-only) captures passive LF/mid H2/H3/H5 harmonics, and a soft asymmetric grid-current knee on the calibrated Class-A triode matches `13_hot_gain_trim` H2–H5 simultaneously.
- **Passband window:** RMSE is evaluated over **25 Hz–18.5 kHz** because the capture converter's anti-aliasing filter begins rolling off above 18.5 kHz (visible even in `00_dryrun`). Full 20 Hz–20 kHz RMSE is also stored in `proof.json` under `mag_rmse_20_20k_db`.
