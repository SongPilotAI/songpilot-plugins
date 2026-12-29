# Passive Aggressive: Reference Hardware Capture Sheet

Template for capturing a 4-band parallel passive tube mastering EQ over a calibrated 48 kHz / 24-bit lossless analog hardware loop:

- **Dry file:** `dry_reel_48k_24b.wav` (48 kHz, 24-bit stereo, 25.0 s)
- **Stream format:** **`Lossless, 48kHz, 24bit`** (never compressed)
- **Output folder:** local `wet/` capture staging directory

## Faceplate Check (Record Before Capturing)

Before bouncing, record the panel HPF/LPF frequency markings:

- **Standard voicing:** HPF = `22, 39, 68, 120, 220 Hz`, LPF = `6k, 7.5k, 9k, 12k, 18 kHz`, Gain +/-20 dB
- **Mastering voicing:** HPF = `12, 16, 23, 30, 39 Hz`, LPF = `15k, 20k, 27k, 40k, 52 kHz`, Gain +/-11 dB (stepped)

Record which version is loaded (`Standard` or `Mastering`) and confirm Stereo-Link is `ON`.

## Step 0: Loopback Dry Run

1. Route the source reel through a clean zero-processing loopback path.
2. Bounce `00_dryrun.wav` at **48 kHz / 24-bit WAV**.
3. Confirm sample alignment and zero dropouts before engaging the hardware unit.

## Step 1: 13-Pass Hardware Capture Run

Engage the reference 4-band parallel passive tube mastering EQ (both channels linked identically, output level at unity unless noted). Save each bounce with these filenames:

| # | Output Filename | Hardware Settings | What It Measures |
|---|---|---|---|
| 1 | `01_flat_pass1.wav` | All 4 bands OFF (IN), HPF/LPF OFF, Gain Trim unity | Tube + transformer floor & flat frequency/phase |
| 2 | `02_flat_pass2.wav` | **Exact same** settings as #1 | Hardware-vs-hardware repeatability baseline |
| 3 | `03_low_shelf_68_boost_wide.wav` | Band 1: Boost, **Shelf**, 68 Hz, Gain ~50%, BW **wide** (CCW) | Wide low shelf shape |
| 4 | `04_low_shelf_68_boost_narrow.wav` | Band 1: Boost, **Shelf**, 68 Hz, Gain ~50%, BW **narrow** (CW) | Shelf resonant counter-dip / overshoot |
| 5 | `05_low_bell_100_boost_mid.wav` | Band 1: Boost, **Bell**, 100 Hz, Gain ~50%, BW mid | Low bell boost curve + Q |
| 6 | `06_low_bell_100_cut_mid.wav` | Band 1: Cut, **Bell**, 100 Hz, Gain ~50%, BW mid | Low bell cut symmetry |
| 7 | `07_lowmid_bell_390_cut.wav` | Band 2: Cut, **Bell**, 390 Hz, Gain ~50%, BW mid | Low-mid bell curve |
| 8 | `08_highmid_bell_2k2_boost.wav` | Band 3: Boost, **Bell**, 2.2 kHz, Gain ~50%, BW mid | High-mid bell curve |
| 9 | `09_high_shelf_12k_boost_wide.wav` | Band 4: Boost, **Shelf**, 12 kHz, Gain ~50%, BW **wide** (CCW) | Wide high shelf air |
| 10 | `10_high_shelf_12k_boost_narrow.wav` | Band 4: Boost, **Shelf**, 12 kHz, Gain ~50%, BW **narrow** (CW) | High shelf overshoot / resonant dip |
| 11 | `11_parallel_interact_low_boost_lowmid_cut.wav` | Band 1: Boost **Shelf** 68 Hz (Gain ~50%, BW mid) **AND** Band 2: Cut **Bell** 180 Hz (Gain ~50%, BW mid) | Parallel band loading & phase interaction |
| 12 | `12_filters_hpf_lpf.wav` | All bands OFF; **HPF step 2** (`39 Hz` Std / `16 Hz` Mst) + **LPF step 4** (`12 kHz` Std / `40 kHz` Mst) | Passive HPF & LPF slopes |
| 13 | `13_hot_gain_trim.wav` | All bands OFF, HPF/LPF OFF, **Gain Trim maxed** | Maximum tube & transformer harmonic distortion |

Disconnect the hardware unit immediately after pass #13 completes.

## Step 2: Analyze Locally

Run the offline analyzer and fitter on the captured WAVs inside `captures/`. Only derived graphs, fitted DSP coefficients, and processed musical A/B demos are published in `BENCHMARK.md`.
