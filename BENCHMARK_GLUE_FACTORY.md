# Glue Factory (`GF-BV`): Hardware Benchmark Report

**Hardware reference measured:** Reference stereo VCA bus compressor captured over a calibrated analog hardware loop (`Lossless, 48 kHz, 24-bit`, 11 passes).

> Note: Factual hardware provenance belongs solely in this benchmark report. No third-party trademarks or geographic claims appear in plugin binaries, CLAP/VST3 descriptors, faceplates, or public web copy.

## Summary

- **Training passes (`01`–`10`, minus hardware comp-in `+2.686 dB` base insertion gain):** mean transfer-curve RMSE **`0.420 dB`** (range `0.0766–0.6501 dB`).
- **Strictly held-out pass (`11_heldout_bus_glue`: `Thr -3 dB`, `4:1`, `10 ms`, `Auto`, `Make-Up +3 dB`, `SC HPF On`):** **`TC RMSE = 0.382 dB`** (`max 0.706 dB`), sidechain `100 Hz` error **`+0.39 dB`**, `v0.2.1` `dH2 +2.1 / dH3 -1.9 dB` (`fast_snap` `0.507 dB`, `dH2 +0.6 dB`, `3.0 Hz` DC blocker added).
- **Repeatability / alignment:** `offset = 0.888` samples identically across all 11 captures; stereo balance `lr_diff = +0.05 dB`.

## Measured Hardware Findings

1. **Comp-in insertion gain (`+2.686 dB`):** Engaging the compressor at `MAKE-UP = 0 dB` adds `+2.686 dB` below threshold relative to bypass (`-0.082 dB`). Glue Factory ships with `unity_trim_db = 0.0 dB` for unity-safe DAW inserts; active-pass comparisons subtract the constant `+2.686 dB` offset.
2. **Ratio-coupled thresholds & effective slopes:** As on classic VCA bus compressors, switching ratios shifts the effective threshold (`-6.167 / 0.000 / +2.910 dB`) with measured effective ratios `[1.78, 3.17, 6.00]` and knee `6.962 dB`.
3. **Pot scaling:** Measured threshold span `1.3502×` panel markings (`thr_offset = -18.595 dBFS` peak); makeup scaling `0.7529×` panel markings.
4. **Sidechain HPF:** Measured difference between `10_sc_hpf_on` and `09_atk_1_rel_0p3` fits a 1st-order HPF at **`139.9 Hz`** (`+6.2 dB` less GR at `50 Hz`, `+3.6 dB` at `100 Hz`).
5. **Attack/Release timing & THD:** `0.1 ms / 0.1 s` measures `att90 = 1.0 ms`, `rel63 = 79.0 ms`, `THD = 0.293%` (authentic fast-attack ripple); `30 ms / 1.2 s` measures `att90 = 31.0 ms`, `rel63 = 193.0 ms`.

## Full Per-Pass Results

| Pass | Split | Transfer RMSE (dB) | SC Err (50 / 100 / 1k Hz) |
| :--- | :--- | ---: | :--- |
| `01_bypass` | train | 0.0766 | +0.14 / +0.13 / +0.13 |
| `02_r2_t0_m0` | train | 0.4272 | +1.11 / +1.35 / +1.56 |
| `03_r4_t0_m0` | train | 0.3744 | +0.89 / +1.03 / +1.16 |
| `04_r10_t0_m0` | train | 0.4926 | +1.16 / +1.24 / +1.27 |
| `05_r4_tm8_m4` | train | 0.4545 | +0.93 / +1.15 / +1.30 |
| `06_r4_tp8_m0` | train | 0.4579 | +0.47 / +0.48 / +0.47 |
| `07_atk_0p1_rel_0p1` | train | 0.5172 | +0.50 / +0.57 / +0.63 |
| `08_atk_30_rel_1p2` | train | 0.6501 | +0.37 / +0.33 / +0.31 |
| `09_atk_1_rel_0p3` | train | 0.4429 | +0.32 / +0.35 / +0.35 |
| `10_sc_hpf_on` | train | 0.3107 | +0.63 / +0.03 / +0.62 |
| **`11_heldout_bus_glue`** | **heldout** | **0.3826** | **+1.63 / +0.39 / +0.86** |

## Reproduction

```bash
cargo build --release -p glue-factory-dsp --bin gf-render
python3 bench/fit_glue_factory.py
```
