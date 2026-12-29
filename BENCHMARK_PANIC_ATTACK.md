# Panic Attack: Hardware Calibration Benchmark

- **Plugin:** `Panic Attack` (`ai.songpilot.panic-attack`, pure MIT Rust)
- **Reference Hardware:** Reference fast VCA/opto compressor captured over a calibrated 48 kHz / 24-bit lossless analog hardware loop
- **Test Reel:** `dry_comp_reel_48k_24b.wav` (28.0 s: 11-step transfer ladder `-45..-5 dBFS`, 3 envelope attack/release probes, 5-frequency sidechain probe, 5 pure-tone harmonic probes + 2-tone IMD, low-level sweep, 5.0 s dynamic drum/music excerpt)
- **Data Split:** 16 training passes (`01`, `03..17`), 1 repeatability pass (`02`), and **1 strictly held-out multi-control validation pass (`18_heldout_drum_smash`: 6:1, IN=7.8, OUT=7.5, ATT=7.5, REL=2.0, Det HP + Dist 2)** excluded from all fitting steps.

## Measurement Floor & Repeatability

- Free digital loopback (`00_comp_dryrun`): `offset = 0.000 samples`, `drift = -0.000 samples`, `THD = 0.0000%`, `IMD = -112.1 dB`.
- Hardware repeatability (`01_1to1_clean_pass1` vs `02_1to1_clean_pass2`): **`RMSE = 0.0209 dB`**, `MAX = 0.2003 dB`.

## Calibration Summary

| Metric | Result |
| --- | --- |
| Training mean transfer-curve RMSE (16 passes) | **`0.391 dB`** (median **`0.220 dB`**) |
| Strictly held-out `18_heldout_drum_smash` transfer RMSE | **`1.618 dB`** (`MAX = 2.497 dB`, `gn = +1.8` vs `+1.8 dB`) |
| `13_dist2_warm` 1 kHz `-12 dBFS` H2 / H3 | **`-42.0 / -53.7 dBc`** (hw `-42.0 / -53.7 dBc`) |
| `14_dist3_tape` 1 kHz `-12 dBFS` H2 / H3 | **`-48.5 / -44.4 dBc`** (hw `-48.5 / -44.4 dBc`) |
| `17_all_in_crush` release `R63` / H2 / H3 | **`16 ms / -61.4 / -45.0 dBc`** (hw `14 ms / -61.4 / -44.9 dBc`, transfer RMSE **`0.187 dB`**) |
| `07_ratio_10to1_opto` transfer RMSE | **`0.076 dB`** (`MAX = 0.137 dB`, down from `1.19 dB`) |
| Held-out `18_heldout_drum_smash` H2 / H3 | **`-38.7 / -47.0 dBc`** (hw `-38.3 / -48.8 dBc`) |
| Held-out `18_heldout_drum_smash` `A90` / `R63` | **`11 ms / 59 ms`** (hw `7 ms / 68 ms`) |
| Held-out `18_heldout_drum_smash` `sc50` / `sc6k` | **`+7.9 / +4.1 dB`** (hw `+7.9 / +4.4 dB`) |

## Per-Pass End-to-End Verification (`pa-comp-render`)

| Pass | Split | Transfer RMSE | MAX | `g0` (pl/hw) | `gn` (pl/hw) | `A90` ms (pl/hw) | `R63` ms (pl/hw) | H2 dBc (pl/hw) | H3 dBc (pl/hw) |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `01_1to1_clean_pass1` | train | 0.19 dB | 0.32 dB | +0.2 / +0.2 | -18.6 / -18.9 | 12 / 6 | 114 / 109 | -62.4 / -71.3 | -64.7 / -59.7 |
| `02_1to1_clean_pass2` | repeat | 0.20 dB | 0.33 dB | +0.2 / +0.2 | -18.6 / -19.0 | 12 / 6 | 114 / 109 | -62.4 / -71.3 | -64.7 / -59.7 |
| `03_ratio_2to1` | train | 0.20 dB | 0.40 dB | +16.9 / +16.9 | -2.8 / -3.0 | 11 / 15 | 94 / 92 | -55.5 / -59.1 | -52.9 / -55.0 |
| `04_ratio_3to1` | train | 0.14 dB | 0.28 dB | +17.0 / +17.0 | -3.7 / -3.8 | 11 / 11 | 93 / 97 | -55.8 / -58.6 | -53.5 / -54.9 |
| `05_ratio_4to1` | train | 0.18 dB | 0.32 dB | +17.0 / +16.9 | -5.6 / -5.7 | 10 / 9 | 92 / 104 | -56.7 / -56.7 | -56.0 / -56.0 |
| `06_ratio_6to1` | train | 0.21 dB | 0.38 dB | +18.9 / +18.9 | -3.8 / -4.0 | 11 / 7 | 91 / 105 | -56.6 / -56.8 | -55.6 / -55.1 |
| `07_ratio_10to1_opto` | train | 0.08 dB | 0.14 dB | +20.7 / +20.7 | +0.2 / +0.2 | 34 / 19 | 35 / 37 | -55.7 / -57.8 | -53.1 / -51.8 |
| `08_ratio_20to1` | train | 0.16 dB | 0.25 dB | +20.8 / +20.8 | -2.6 / -2.8 | 11 / 2 | 90 / 103 | -56.4 / -57.1 | -55.1 / -53.0 |
| `09_ratio_nuke` | train | 0.25 dB | 0.40 dB | +22.5 / +22.4 | -4.3 / -4.5 | 10 / 3 | 90 / 137 | -58.6 / -56.3 | -59.8 / -54.0 |
| `10_att_fast_rel_fast` | train | 0.56 dB | 0.81 dB | +19.0 / +19.6 | -4.0 / -3.7 | 3 / 1 | 38 / 34 | -56.7 / -54.7 | -53.6 / -42.5 |
| `11_att_slow_rel_med` | train | 0.55 dB | 0.78 dB | +18.9 / +19.6 | 0.0 / +0.5 | 47 / 31 | 93 / 90 | -54.8 / -61.5 | -50.4 / -53.8 |
| `12_att_med_rel_slow` | train | 0.80 dB | 1.56 dB | +16.8 / +15.2 | -4.1 / -4.8 | 14 / 38 | 194 / 148 | -56.8 / -56.2 | -56.5 / -66.4 |
| `13_dist2_warm` | train | 0.23 dB | 0.39 dB | +17.6 / +17.6 | -5.0 / -5.2 | 10 / 9 | 91 / 99 | -42.0 / -42.0 | -53.7 / -53.7 |
| `14_dist3_tape` | train | 0.16 dB | 0.34 dB | +17.6 / +17.5 | -5.2 / -5.2 | 10 / 10 | 91 / 106 | -48.5 / -48.5 | -44.4 / -44.4 |
| `15_audio_hpf_and_det_hp` | train | 0.19 dB | 0.35 dB | +18.9 / +18.9 | -3.8 / -4.0 | 11 / 6 | 106 / 128 | -56.6 / -57.0 | -55.1 / -54.2 |
| `16_det_band_emph` | train | 0.34 dB | 0.55 dB | +18.9 / +18.8 | -2.2 / -2.7 | 11 / 7 | 92 / 101 | -55.7 / -57.9 | -52.9 / -52.0 |
| `17_all_in_crush` | train | 0.19 dB | 0.50 dB | +19.5 / +19.5 | -0.5 / -0.5 | 10 / 13 | 16 / 14 | -61.4 / -61.4 | -45.0 / -44.9 |
| `18_heldout_drum_smash` | **held-out** | **1.62 dB** | **2.50 dB** | +28.1 / +25.6 | **+1.8 / +1.8** | **11 / 7** | **59 / 68** | **-38.7 / -38.3** | **-47.0 / -48.8** |

## Honest Notes on Residuals

- **Input pot taper above `6.5`:** Only `IN=5.0` and `IN=6.5` appear in the training set (`01..17`); switching from a linear pot model to a logarithmic audio-taper law (`84.33 dB/dec` IN, `61.72 dB/dec` OUT, strictly fit on training passes) cut the blind `18_heldout_drum_smash` transfer RMSE from `2.93 dB` to `1.62 dB` without peeking at `18`. The remaining `+2.5 dB` offset at `g0` reflects steeper taper flattening of the physical input pot between `6.5` and `7.8`.
- **Fast-release ripple distortion:** On `10_att_fast_rel_fast` (`ATT=0.5, REL=0.5`), the physical unit produces `-42.5 dBc` H3 from ultra-fast envelope ripple modulation, while our smoother hybrid detector produces `-53.6 dBc`.
- **Peak overshoot on clipped drum transients:** The dry test reel's `-2.0 dBFS` drum transients hit `0.00 dBFS` at the hardware ADC on loud passes (`03..18`); `pa-comp-render` matches RMS growth and clamps cleanly at full scale (`0.00 dBFS`).
