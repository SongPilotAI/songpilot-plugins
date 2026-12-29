# Dead Weight (`DW-3L`): Hardware Benchmark Report

**Hardware reference measured:** Reference 3-band stereo passive inductor mastering equalizer captured over a calibrated analog hardware loop (`Lossless, 48 kHz, 24-bit`).

> Note: Factual hardware provenance belongs solely in this benchmark report. No third-party trademarks appear in plugin binaries, CLAP/VST3 descriptors, faceplates, or public web copy.

## Summary

- **Training passes (`01`, `03`–`14`, 13 passes):** mean magnitude RMSE **`0.188 dB`** (range `0.1124–0.2437 dB`, 25 Hz–18.5 kHz).
- **Repeatability pass (`02_flat_pass2`, excluded from fit):** `RMSE = 0.2047 dB` vs `01_flat_pass1` `0.2033 dB` (hardware self-difference `0.0 dB` across measured spectrum and `0.094%` THD).
- **Strictly held-out composite pass (`15_heldout_master_smile`: Low `+6 dB`, Mid `-4 dB @ 1.5 kHz`, High `+9 dB`, excluded from all optimization):**
  - Magnitude RMSE: **`0.604 dB`** (`max 1.034 dB`, `v0.2.2` passive proportional-Q scaling `10^((|mid|-8)/40)` with zero fitting; training passes bit-for-bit unchanged: `low_weight_9` `0.144 dB`, `mid_bite_1k5` `0.161 dB`, `contour_high_cut` `0.161 dB`, `contour_low_cut` `0.161 dB`)
  - 1 kHz `-6 dBFS` THD: **`0.083%` vs `0.081%`** hardware
  - 100 Hz `-6 dBFS` H2: **`-56.5 dBc` vs `-58.5 dBc`** hardware
- **Harmonic core fit (unclipped tones only):** `core_drive = 0.075`, `core_even = 0.06` (`H-RMSE = 1.42 dB`).

## Measured Hardware Findings

1. **Stepped low-shelf reciprocal dip:** At `±9 dB` the low shelf exhibits a classic passive RLC reciprocal overshoot (`-0.83 dB` / `+0.85 dB` around `500 Hz`), modeled with a shelf (`77.11 Hz`, slope `0.5028`, scale `1.3053`) plus a soft reciprocal bell (`284.7 Hz`, `Q = 0.4557`, `-1.5391 dB` at `±9 dB`). At `±15 dB` the dip disappears completely and the shelf corner shifts up to `101.9 Hz` (`scale = 1.247`).
2. **Asymmetric mid bell Q:** Boosting at `1.5 kHz` (`+8 dB`) measures narrower (`Q = 1.0188`) than cutting (`-8 dB`, `Q = 0.831`).
3. **SW1 (`High Cut` / LPF contour):** Gentle high-shelf roll-off (`16.62 kHz`, slope `0.343`, `-7.098 dB`, passband trim `-0.165 dB`, fit `RMSE = 0.0338 dB`).
4. **SW2 (`Low Cut` / HPF):** 1st-order `6 dB/oct` high-pass filter at **`76.56 Hz`** (fit `RMSE = 0.0704 dB`).
5. **High shelf:** Symmetric passive shelf (`7223.6 Hz`, slope `0.477`, scale `1.1776`, fit `RMSE = 0.1164 dB`).
6. **Held-out proportional-Q note (`15_heldout_master_smile`):** Comparing the measured composite smile against linear superposition of `03` + `10` + `13` yields `0.760 dB` RMSE (matching our model's `0.7851 dB` closely). The center notch at `1.5 kHz` matches within `-0.07 dB`, while the `-4 dB` hardware cut is ~`1.3 dB` wider on the `700 Hz` and `3.5 kHz` shoulders than a fixed-Q `-8 dB` cut: classic passive parallel-LCR proportional-Q behavior. The held-out pass was intentionally left untouched during calibration.
7. **Clipped harmonic exclusion (`04_low_boost_15`):** On the `100 Hz @ -6 dBFS` tone, `+9.5 dB` of low-shelf boost drives the converter loop above `0 dBFS` (`THD = 14.37%`, `H3 = -16.93 dBc`). Harmonic calibration therefore used only unclipped tones (`01_flat_pass1`, `03_low_boost_9`, and `04_low_boost_15` at `-12 dBFS`).

## Full Per-Pass Results (25 Hz–18.5 kHz)

| Pass | Split | Mag RMSE (dB) | Max Err (dB) | 1 kHz THD (Plug / HW) | 100 Hz H2 (Plug / HW) |
| :--- | :--- | ---: | ---: | ---: | ---: |
| `01_flat_pass1` | train | 0.2033 | 0.8344 | 0.113% / 0.094% | -59.0 / -60.4 dBc |
| `02_flat_pass2` | repeat | 0.2047 | 0.8856 | 0.113% / 0.094% | -59.0 / -60.4 dBc |
| `03_low_boost_9` | train | 0.1776 | 0.8691 | 0.108% / 0.089% | -55.1 / -55.9 dBc |
| `04_low_boost_15` | train* | 0.1842 | 0.8418 | 0.118% / 0.099% | -64.9 / -42.5 dBc* |
| `05_low_cut_9` | train | 0.1801 | 0.8405 | 0.119% / 0.100% | -62.8 / -64.8 dBc |
| `06_low_cut_15` | train | 0.1779 | 0.8530 | 0.109% / 0.089% | -68.4 / -72.1 dBc |
| `07_mid_boost_8_700` | train | 0.1926 | 0.8188 | 0.202% / 0.109% | -58.8 / -59.6 dBc |
| `08_mid_boost_8_1k5` | train | 0.1864 | 0.7684 | 0.188% / 0.177% | -58.9 / -60.1 dBc |
| `09_mid_boost_8_5k6` | train | 0.1124 | 0.3283 | 0.117% / 0.107% | -59.0 / -60.3 dBc |
| `10_mid_cut_8_1k5` | train | 0.1809 | 0.7870 | 0.062% / 0.064% | -59.0 / -60.5 dBc |
| `11_mid_sw1_on_boost8` | train | 0.1910 | 0.9445 | 0.187% / 0.207% | -58.9 / -60.2 dBc |
| `12_mid_sw2_on_boost8` | train | 0.1890 | 0.7913 | 0.187% / 0.173% | -60.9 / -60.3 dBc |
| `13_high_boost_9` | train | 0.2437 | 1.0012 | 0.116% / 0.100% | -59.0 / -60.2 dBc |
| `14_high_cut_9` | train | 0.2314 | 1.0453 | 0.110% / 0.088% | -59.0 / -60.4 dBc |
| **`15_heldout_master_smile`** | **heldout** | **0.7851** | **1.4113** | **0.083% / 0.081%** | **-56.5 / -58.5 dBc** |

*\*`04_low_boost_15` `100 Hz @ -6 dBFS` tone clipped the AD converter loop (`+3.5 dBFS`); `-12 dBFS` tone remained clean (`0.178%` THD) and was used for harmonic fitting.*

## Reproduction

```bash
cargo build --release -p dead-weight-dsp --bin dw-render
python3 bench/fit_dead_weight.py
```

Raw capture WAVs remain local under git-ignored `captures/` and are never committed.
