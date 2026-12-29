# DAW Verification: Wave 1 (`v0.1.0`)

Real-DAW scan, instantiation, state serialization, render, and cross-format null verification for all four `v0.1.0` SongPilot plugins on **Linux x86_64**.

## 1. `clap-validator 0.4.1`

Command:

```bash
clap-validator validate ~/.clap/PassiveAggressive.clap ~/.clap/PanicAttack.clap ~/.clap/Uncultured.clap ~/.clap/RedTape.clap
```

Result across all four plugins:

- **`176 tests run, 132 passed, 0 failed, 0 warnings, 44 skipped`**

Key protocol validations passed by every plugin:
- Descriptor consistency, feature categories, duplicate checks, `RTLD_NOW` scan, scan timing
- Out-of-place & in-place f32 audio processing, double out-of-place, sleep/denormal handling
- Multi-sample-rate activation & processing across `1 kHz–768 kHz` (including `8 kHz` and fractional rates)
- Varying & random block sizes (`1..16384`), reset/reactivate lifecycle
- Parameter fuzzing (basic, bounds, sample-accurate, modulation) and default-value checks
- Invalid empty/random state rejection + deterministic state reproducibility (`basic`, `binary`, `buffered` prime-byte-chunk reload with `HostParams::rescan`)
- Null, fuzzed, and sample-accurate transport stress tests

*(44 skipped tests correspond to optional extensions not implemented in `v0.1.0`, such as note ports, embedded GUI, and preset discovery.)*

## 2. REAPER `7.86/linux-x86_64`

### Plugin Scan & Live FX Instantiation

Portable REAPER scanned `~/.clap` and `~/.vst3` cleanly and recognized all four plugins with matching vendor (`SongPilot`):

| Plugin | CLAP ID | VST3 ID | Total Params (incl. Bypass/Wet/Delta) | State Chunk Magic |
| --- | --- | --- | ---: | --- |
| Passive Aggressive | `ai.songpilot.passive-aggressive` | `2024545760{98BC586718F4526885C44EDE337C386E}` | 30 | `PAEQ` |
| Panic Attack | `ai.songpilot.panic-attack` | `231649671{9C98C7BD1A885091924031DD372AD1F7}` | 16 | `PKDY` |
| Uncultured | `ai.songpilot.uncultured` | `1244847108{9A1DFAA4A3CA565EB16F2A902FD4B6EC}` | 13 | `UC2T` |
| Red Tape | `ai.songpilot.red-tape` | `2085549110{730F0160CEF95A4F8962FCC1345A7214}` | 10 | `RTMB` |

Live ReaScript check (`reaper.TrackFX_AddByName`) added all four VST3 plugins to a stereo bus track (`idx=0..3`, all `ok=true`) and serialized their binary state chunks cleanly into `.rpp`.

### Offline Render & CLAP-vs-VST3 Bit-Parity Test

Rendered a 5.0 s 48 kHz / 24-bit drum/music excerpt (dry RMS `-24.54 dBFS`) through each plugin individually (CLAP and VST3) and as a 4-plugin serial mastering chain (`Passive Aggressive → Panic Attack → Uncultured → Red Tape`):

| Target | Format | Finite | RMS (dBFS) | ΔRMS (dB) | Diff vs Dry (dB) | CLAP vs VST3 Null (dB) |
| --- | --- | :---: | ---: | ---: | ---: | ---: |
| Passive Aggressive | CLAP / VST3 | Yes | -24.44 | +0.10 | -27.99 | **`-240.00 dB`** |
| Panic Attack | CLAP / VST3 | Yes | -14.58 | +9.96 | -16.68 | **`-240.00 dB`** |
| Uncultured | CLAP / VST3 | Yes | -42.43 | -17.89 | -25.35 | **`-240.00 dB`** |
| Red Tape | CLAP / VST3 | Yes | -22.37 | +2.17 | -27.37 | **`-240.00 dB`** |
| 4-Plugin Chain | CLAP / VST3 | Yes | -30.36 | -5.82 | -27.29 | **`-240.00 dB`** |

- Every single CLAP and VST3 render is **bit-for-bit identical** (`-240.00 dB` measurement floor).
- Note on `Uncultured` default output (`-17.89 dB`): default knobs match the hardware calibration reference position (`Output = 3.8`). Turn up `Output` for unity makeup.

## 3. Licensing & Symbol Exports

- `python3 scripts/check_licenses.py`: **passed** (pure MIT / permissive dependencies; zero GPL/AGPL).
- `nm -D` confirmed both `clap_entry` and `GetPluginFactory` are exported in all four Linux `.so` binaries (`libpassive_aggressive.so`, `libpanic_attack.so`, `libuncultured.so`, `libred_tape.so`).
- Cross-OS macOS Universal (`arm64` + `x86_64`) and Windows x64 builds are compiled and packaged by `.github/workflows/release.yml` (tagged releases also attach `SHA256SUMS.txt`).

---

# DAW Verification: Wave 2 (`v0.2.0`, All 11 Plugins)

## 1. `clap-validator 0.4.1` (All 11 Plugins)

Command:

```bash
clap-validator validate dist/linux/clap/*.clap
```

Result across all eleven plugins (`PassiveAggressive`, `PanicAttack`, `Uncultured`, `RedTape`, `DeadWeight`, `HeavyCream`, `GlueFactory`, `ShortFuse`, `LowBlow`, `BlueCollar`, `ChannelNine`):

- **`484 tests run, 363 passed, 0 failed, 0 warnings, 121 skipped`**

Added subnormal/denormal output flushing (`if s.is_subnormal() { *s = 0.0; }`) on all seven Wave 2 wrappers so `process-audio-denormals` and `process-sleep-process-status` pass cleanly with zero warnings.

## 2. REAPER `7.86/linux-x86_64` (Wave 2 Plugins)

Portable REAPER scanned `~/.clap` and `~/.vst3` cleanly, instantiated all seven Wave 2 VST3 plugins via ReaScript `TrackFX_AddByName` (`idx=0..6`, all `ok=true`), and rendered the 5.0 s 48 kHz / 24-bit excerpt (dry RMS `-24.54 dBFS`) through CLAP, VST3, and a full 7-plugin serial chain:

| Plugin | CLAP ID | VST3 ID | Total Params | ΔRMS (dB) | Diff vs Dry (dB) | CLAP vs VST3 Null (dB) |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| Dead Weight | `ai.songpilot.dead-weight` | `1465703330{41E0804B0FA759E392530B72FABBF64A}` | 12 | -0.03 | -28.26 | **`-240.00 dB`** |
| Heavy Cream | `ai.songpilot.heavy-cream` | `344193884{84A17FD05F845C96B971F36031EFB6A7}` | 17 | -0.00 | -28.25 | **`-240.00 dB`** |
| Glue Factory | `ai.songpilot.glue-factory` | `206462049{6B22AA05ECD952E08536CAFF5FC87BD5}` | 12 | -1.68 | -28.89 | **`-240.00 dB`** |
| Short Fuse | `ai.songpilot.short-fuse` | `1436626258{BF37D9DC06705AA8A0EE248BE747B805}` | 12 | -11.10 | -26.50 | **`-240.00 dB`** |
| Low Blow | `ai.songpilot.low-blow` | `1788563548{3313ACE3722550D79CA7AC312BA87205}` | 14 | -0.00 | -28.25 | **`-240.00 dB`** |
| Blue Collar | `ai.songpilot.blue-collar` | `98024380{E0B1FDC852B35900998F1F4541750566}` | 9 | +10.89 | -15.67 | **`-240.00 dB`** |
| Channel Nine | `ai.songpilot.channel-nine` | `1757494698{71F5DAEAB5955D8580059C9E56FE1662}` | 11 | -0.90 | -28.94 | **`-240.00 dB`** |
| 7-Plugin Chain | - | - | - | -1.25 | -26.99 | **`-240.00 dB`** |

- Every single Wave 2 CLAP and VST3 render (and the 7-plugin serial chain) is **finite and bit-for-bit identical (`-240.00 dB`)**.
- Pure MIT / permissive license audit (`python3 scripts/check_licenses.py`): **passed**.
