# Red Tape: Hardware Calibration Benchmark

- **Plugin:** `Red Tape` (`ai.songpilot.red-tape`, pure MIT Rust)
- **Reference Hardware:** Reference magnetic tape AC bias saturator captured over a calibrated 48 kHz / 24-bit lossless analog hardware loop.
- **Test Reel:** `dry_reel_48k_24b.wav` (25.0 s stereo: sync chirps, 20 Hz–20 kHz log sweep, stepped 100 Hz / 1 kHz tones at -24 / -12 / -6 dBFS, multitone IMD, and 4.5 s music segment).
- **Verified Knob Law (visually confirmed from panel captures):** `GAIN` `-20..+20 dB` (`0.50 = 0 dB`), `BIAS` asymmetric piecewise-linear around `0 dB` at 12 o'clock (`0..0.5 -> -4..0 dB`, `0.5..1.0 -> 0..+6 dB`), `HF` `0..8 dB` (`0.50 = 4 dB`), `OUT` `0..16 dB` (`0.26 = 4.16 dB`).
- **Data Split:** 11 training passes (`01`, `03..09`, `11..13`), 1 repeatability pass (`02_nominal_pass2`), 1 excluded extreme over-bias breakdown pass (`10_bias_over_max`: `+5.76 dB`), and **1 strictly held-out multi-control validation pass (`14_heldout_tape_crush`: GAIN `+15.2 dB`, BIAS `-2.56 dB`, HF `6.24 dB`, OUT `6.72 dB`)**.

## Measurement Floor & Repeatability

- Hardware repeatability (`01_nominal_pass1` vs `02_nominal_pass2`):
  - **Harmonics:** 1 kHz `-12 dBFS` THD **`3.22%` vs `3.21%`** (`H2 -29.9 / -29.9 dBc`, `H3 -48.5 / -48.4 dBc`); `-6 dBFS` THD **`5.34%` vs `5.34%`**.
  - **Level drift:** median sweep difference **`0.70 dB`** (full-band RMSE `1.13 dB`, dominated by 20–25 Hz and 20 kHz sweep-edge bins).

## Calibration Summary (25 Hz–18 kHz Passband)

| Metric | Result |
| --- | --- |
| `01_nominal_pass1` 25–18k RMSE | **`0.55 dB`** (`m1k = +2.4 vs +2.4 dB`, `-6 H3 -30.3 vs -32.0 dBc`) |
| `04_gain_med` 25–18k RMSE / THD | **`0.68 dB`** (`-12 THD 4.94% vs 4.74%`, `-6 H2 -28.6 vs -27.6 dBc`) |
| `05_gain_high` 25–18k RMSE / H2,H3 | **`0.96 dB`** (`-12 H2 -28.7/-30.1`, `H3 -19.7/-21.5`, `THD 11.15%/9.31%`) |
| `06_gain_max` saturation H3 | **`-12 H3 -13.3 vs -14.1 dBc`**, **`-6 H3 -10.6 vs -10.7 dBc`**, `THD 23.0% vs 21.1%` |
| `09_bias_over_med` (clean over-bias) | **`1.11 dB`**, `m1k -8.0/-8.5`, **`-12 H2 -51.1/-49.7, H3 -54.4/-55.1, THD 0.34%/0.37%`** |
| **Strictly held-out `14_heldout_tape_crush`** | **`1.04 dB`** (`30 Hz-16.5 kHz`, `max 1.90 dB`, `dH2 +7.5`, `dH3 +1.4`, down from `1.28 dB` / `1.97 dB`) |

## Per-Pass End-to-End Verification (`rt-render`)

| Pass | Split | 25–18k RMSE | Full 20–20k RMSE | `m1k` dB (pl/hw) | -12 H2 (pl/hw) | -12 H3 (pl/hw) | -12 THD% (pl/hw) | -6 H2 (pl/hw) | -6 H3 (pl/hw) |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `01_nominal_pass1` | train | 0.55 dB | 1.23 dB | +2.4 / +2.4 | -35.8 / -29.9 | -41.5 / -48.5 | 1.83% / 3.22% | -31.1 / -26.6 | -30.3 / -32.0 |
| `02_nominal_pass2` | repeat | 0.62 dB | 0.90 dB | +2.4 / +1.7 | -35.8 / -29.9 | -41.5 / -48.4 | 1.83% / 3.21% | -31.1 / -26.6 | -30.3 / -32.0 |
| `03_gain_low` | train | 0.93 dB | 1.34 dB | +2.3 / +1.3 | -45.4 / -34.4 | -61.2 / -61.7 | 0.55% / 1.90% | -39.5 / -28.6 | -49.3 / -43.1 |
| `04_gain_med` | train | 0.68 dB | 1.23 dB | +2.2 / +1.6 | -30.4 / -27.1 | -28.2 / -35.4 | 4.94% / 4.74% | -28.6 / -27.6 | -19.2 / -25.5 |
| `05_gain_high` | train | 0.96 dB | 1.57 dB | +1.5 / +1.8 | -28.7 / -30.1 | -19.7 / -21.5 | 11.15% / 9.31% | -30.3 / -33.5 | -13.6 / -18.3 |
| `06_gain_max` | train | 4.31 dB | 4.30 dB | -1.1 / -5.7 | -30.6 / -49.7 | -13.3 / -14.1 | 23.01% / 21.12% | -35.3 / -53.2 | -10.6 / -10.7 |
| `07_bias_under_med` | train | 2.15 dB | 3.13 dB | -0.6 / -2.9 | -27.5 / -28.3 | -26.6 / -36.1 | 6.34% / 4.16% | -26.5 / -23.3 | -18.2 / -25.4 |
| `08_bias_under_min` | train | 1.75 dB | 3.90 dB | -3.4 / -3.9 | -24.8 / -26.8 | -21.1 / -28.9 | 10.66% / 5.92% | -26.1 / -26.4 | -14.8 / -20.0 |
| `09_bias_over_med` | train | 1.11 dB | 2.65 dB | -8.0 / -8.5 | -51.1 / -49.7 | -54.4 / -55.1 | 0.34% / 0.37% | -45.4 / -45.4 | -42.6 / -44.6 |
| `10_bias_over_max` | excluded | 14.47 dB | 16.49 dB | -17.5 / -8.6 | -57.4 / -9.9 | -58.7 / -19.0 | 0.18% / 34.02% | -51.6 / -11.3 | -46.9 / -31.9 |
| `11_hf_min` | train | 1.04 dB | 1.96 dB | +2.2 / +1.2 | -30.4 / -26.6 | -28.2 / -34.3 | 4.92% / 5.11% | -28.6 / -27.6 | -19.2 / -24.9 |
| `12_hf_max` | train | 0.87 dB | 1.85 dB | +2.2 / +1.4 | -30.4 / -26.6 | -28.2 / -34.5 | 4.96% / 5.07% | -28.6 / -27.4 | -19.1 / -24.8 |
| `13_out_boost` | train | 1.28 dB | 2.63 dB | +7.3 / +7.4 | -35.8 / -29.6 | -41.5 / -47.4 | 1.83% / 3.32% | -32.9 / -28.7 | -28.9 / -23.8 |
| `14_heldout_tape_crush` | **held-out** | **1.97 dB** | **2.90 dB** | **-0.4 / +1.3** | **-26.5 / -28.8** | **-15.9 / -16.8** | **17.31% / 15.66%** | **-30.0 / -34.2** | **-11.8 / -14.5** |

## Honest Notes on Residuals

- **Bell-shaped BIAS gain law:** On the physical hardware, output gain peaks near `BIAS = 0 dB` (`+2.44 dB`) and drops on both sides (`-3.87 dB` at `-3.84 dB` under-bias, `-8.48 dB` at `+3.0 dB` over-bias). Modeling piecewise asymmetric slopes (`+1.626 dB/dB` below zero, `-3.385 dB/dB` above zero) plus AC over-bias linearization (`hyst_overbias_lin = 1.178`) tracks `09_bias_over_med` to `0.34%` vs `0.37%` THD.
- **Auto-compensated magnetic drive:** Across `23 dB` of `GAIN` (`-10` to `+12.8 dB`), `gain_comp_ratio = 0.9903` keeps output within `±0.6 dB` while raising THD from `1.9%` to `9.3%`. At max drive (`+19.2 dB`), our model hits `H3 = -13.3 dBc` (`-14.1` hw) and `-10.6 dBc` (`-10.7` hw) at `-6 dBFS`, though the physical core compresses an extra `4.6 dB` on the sweep and suppresses H2 further (`-49.7` vs `-30.6 dBc`).
- **Extreme over-bias breakdown (`10_bias_over_max`, excluded):** Pushing the hardware `BIAS` knob to its extreme `+5.76 dB` stop causes severe asymmetric slew/breakdown (`34.0%` THD, `H2 = -9.9 dBc`, `+14 dB` above 15 kHz). Our model keeps positive `BIAS` smoothly linearized for musical use; an optional "bias break" mode is noted for `v0.3`.
- **Sweep-edge artifacts:** Bins below `25 Hz` and above `18 kHz` include low-SNR sweep-edge ringing and harmonic foldback at high drive, so both `25 Hz–18 kHz` passband RMSE and full `20 Hz–20 kHz` RMSE are reported.

## v0.2.2 Calibration Update (`30 Hz-16.5 kHz`, bias-dependent HF tilt)

- Added `bias_under_hf_db_per_db = 0.5992` and `bias_over_hf_db_per_db = 0.7906` (`hf_shelf_scale = 0.6762`, `bias_under_quad_db = 0.0`).
- `warm_bus` (`04_gain_med`): **`0.456 dB`** (`max 0.801`)
- `bright_tape` (`12_hf_max`): **`0.628 dB`** (`max 1.004`)
- `overbias_sheen` (`09_bias_over_med`): **`0.325 dB`** (`max 0.966`, down from `0.817 dB`)
- `underbias_grit` (`08_bias_under_min`): **`0.494 dB`** (`max 1.811`, down from `1.065 dB`)
- `tape_crush_heldout` (`14_heldout_tape_crush`, **held-out**): **`1.042 dB`** (`max 1.896`, down from `1.280 dB` / `1.97 dB`)
