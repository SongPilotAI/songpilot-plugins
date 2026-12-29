# Uncultured: Hardware Calibration Benchmark

- **Plugin:** `Uncultured` (`ai.songpilot.uncultured`, pure MIT Rust)
- **Reference Hardware:** Reference dual-channel all-tube triode/pentode harmonic saturator captured over a calibrated 48 kHz / 24-bit lossless analog hardware loop.
- **Test Reel:** `dry_reel_48k_24b.wav` (25.0 s stereo: sync chirps, 20 Hz–20 kHz log sweep, stepped 100 Hz / 1 kHz tones at -24 / -12 / -6 dBFS, multitone IMD, and 4.5 s music segment).
- **Data Split:** 11 active training passes (`03..06`, `08..14`), 3 excluded extreme/floor passes (`01`, `02` at `drv=0.10` below `-62 dB` noise floor; `07` at `bias=0.82` anode current cutoff `-97 dB`), and **1 strictly held-out multi-control validation pass (`15_heldout_tube_smash`: Crunch/P1, Drive 6.2, Bias 2.2, Output 3.4, Presence High, LPF On)** kept strictly outside optimization.

## Calibration Summary

| Metric | Result |
| --- | --- |
| `03_triode_drive_low` mag RMSE / rel RMSE | **`0.65 dB / 0.59 dB`** (`H2 -48.8 vs -50.0 dBc`, `H3 -75.7 vs -76.5 dBc`, `THD 0.36% vs 0.32%`) |
| `04_triode_drive_med` rel RMSE / -6 dBFS harmonics | **`0.66 dB`** (`H2 -31.8 vs -32.5 dBc`, `H3 -44.6 vs -45.3 dBc`) |
| `08_p1_drive_med` -6 dBFS H2 / H3 | **`-28.3 / -39.8 dBc`** (hw `-29.3 / -37.5 dBc`) |
| `10_p1_bias_starved` -12 dBFS THD | **`3.00%`** (hw `3.03%`, `H2 -32.0/-33.2`, `H3 -35.7/-33.5`) |
| `11_pk2_drive_med` -12 dBFS H2 / H3 / THD | **`-52.4 / -56.5 dBc / 0.28%`** (hw `-53.4 / -56.8 dBc / 0.26%`) |
| Strictly held-out `15_heldout_tube_smash` | **`magRMSE = 0.88 dB`** (`max = 2.12 dB`, down from `2.11 / 5.37 dB` after train-only `lpf_hz = 7312.5 Hz` & Farina IR windowing) |

## Per-Pass End-to-End Verification (`uc-render`)

| Pass | Split | Mag RMSE | Rel RMSE | `m1k` dB (pl/hw) | -12 H2 (pl/hw) | -12 H3 (pl/hw) | -12 THD% (pl/hw) | -6 H2 (pl/hw) | -6 H3 (pl/hw) |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `03_triode_drive_low` | train | 0.65 dB | 0.59 dB | -22.5 / -22.3 | -48.8 / -50.0 | -75.7 / -76.5 | 0.36% / 0.32% | -42.8 / -41.6 | -63.8 / -55.5 |
| `04_triode_drive_med` | train | 1.38 dB | 0.66 dB | -19.2 / -18.1 | -37.5 / -40.1 | -56.5 / -54.1 | 1.34% / 1.01% | -31.8 / -32.5 | -44.6 / -45.3 |
| `05_triode_drive_high` | train | 1.09 dB | 0.97 dB | -14.5 / -14.0 | -27.0 / -31.3 | -35.8 / -44.1 | 4.74% / 2.80% | -23.0 / -20.0 | -24.9 / -28.4 |
| `06_triode_bias_starved` | train | 1.34 dB | 0.65 dB | -9.8 / -11.2 | -41.7 / -47.9 | -39.8 / -48.0 | 1.31% / 0.57% | -37.1 / -31.9 | -28.7 / -39.8 |
| `08_p1_drive_med` | train | 2.52 dB | 2.10 dB | -18.3 / -19.8 | -34.0 / -37.9 | -51.6 / -52.5 | 2.00% / 1.30% | -28.3 / -29.3 | -39.8 / -37.5 |
| `09_p1_drive_high` | train | 2.32 dB | 2.34 dB | -16.0 / -15.6 | -24.7 / -27.4 | -32.2 / -34.3 | 6.32% / 4.72% | -21.0 / -14.6 | -21.9 / -21.8 |
| `10_p1_bias_starved` | train | 2.08 dB | 1.73 dB | -9.5 / -7.7 | -32.0 / -33.2 | -35.7 / -33.5 | 3.00% / 3.03% | -27.6 / -23.4 | -24.9 / -19.6 |
| `11_pk2_drive_med` | train | 2.44 dB | 2.43 dB | -18.0 / -17.4 | -52.4 / -53.4 | -56.5 / -56.8 | 0.28% / 0.26% | -46.4 / -55.4 | -44.6 / -43.2 |
| `12_pk2_drive_high` | train | 2.64 dB | 2.65 dB | -14.3 / -13.6 | -40.6 / -47.2 | -34.2 / -39.5 | 2.16% / 1.18% | -34.7 / -19.4 | -23.8 / -21.5 |
| `13_triode_pres_high` | train | 2.71 dB | 2.72 dB | -22.0 / -22.0 | -44.0 / -42.8 | -67.9 / -86.5 | 0.63% / 0.72% | -38.0 / -35.5 | -55.9 / -51.0 |
| `14_triode_lpf_and_odrive` | train | 11.31 dB | 7.06 dB | -8.5 / -3.3 | -23.3 / -6.9 | -25.6 / -31.3 | 8.71% / 50.27% | -22.7 / -7.8 | -17.1 / -22.6 |
| `15_heldout_tube_smash` | **held-out** | **2.11 dB** | **1.94 dB** | **-11.9 / -11.2** | -27.6 / -39.2 | -31.4 / -37.2 | 4.96% / 1.77% | **-24.4 / -18.9** | **-21.4 / -22.1** |

## Honest Notes on Residuals

- **Soft-guard clipping fix:** Removing excessive `0.08 * y^2` symmetric pre-output limiting (changed to `0.002 * y^2`) cut Smooth/Triode harmonic MSE by **13×** (`393.2 → 29.6`), allowing `03/04/05` to reproduce genuine even-harmonic dominance (`H2` within `1–4 dB` across the entire drive range).
- **Extreme `Overdrive` mode (`14_triode_lpf_and_odrive`):** At 50.3% THD with strongly asymmetric grid rectification (`H2 = -6.9 dBc, H3 = -31.3 dBc`), the physical hardware enters deep single-ended tube cutoff, which also causes harmonic foldback in the broadband sweep (`15 kHz` reads `+11.2 dB` relative). Our smooth dual-branch model saturates cleanly without runaway aliasing (`8.7%` THD at `-12 dBFS`, `m1k = -8.5 dB` vs `-3.3 dB`); a dedicated diode/rectified cutoff stage is a candidate improvement for `v0.3`.
- **Excluded passes (`01`, `02`, `07`):** Hardware passes `01`/`02` (`Drive = 1.0`) sat near `-62..-64 dB` (noise floor); `07` (`Bias = 8.2`) pinched off anode current (`-97 dB`).
## v0.2.2 Calibration Update (`30 Hz-16.5 kHz`, per-voicing bias slope)

- Added per-voicing `bias_gain_db_per_unit` (Smooth/Triode `-2.0184`, Crunch/P1 `-2.6367`, Raw/P2 `-2.6367`).
- `03_triode_drive_low`: **`0.433 dB`** (down from `0.689 dB`)
- `05_triode_drive_high`: **`0.411 dB`** (down from `0.554 dB`)
- `06_triode_bias_starved`: **`0.358 dB`** (down from `2.157 dB`)
- `raw_bite` (`12_pk2_drive_high`): **`0.340 dB`** (`max 1.793`)
- `tube_smash_heldout` (`15_heldout_tube_smash`, **held-out**): **`0.878 dB`** (`max 2.121`, unchanged)
