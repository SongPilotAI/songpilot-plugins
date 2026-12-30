# songpilot-plugins

[SongPilot](https://songpilot.ai)'s free, open-source (MIT) audio plugin line, written in pure Rust (`clack-plugin` + `clap-wrapper`), targeting **CLAP**, **VST3**, and **AUv2** (macOS, Apple `auval`-validated) with zero GPL/AGPL dependencies and zero telemetry.

Browse plugins, interactive faceplates, and direct downloads at **[songpilot.ai/plugins](https://songpilot.ai/plugins)**.

> **UI:** Starting in **`v0.3.0`**, every plugin ships with a **native embedded Monument Champagne DAW GUI** built in pure-MIT Rust (`crates/sp-gui`: `baseview` + `softbuffer` + `tiny-skia` + `fontdue`), featuring machined knobs, chrome bat toggles, live EQ curve scopes, analog VU/GR meters, glowing dual vacuum tubes, magnetic tape B-H hysteresis scope, the SongPilot winged-note medallion, and an in-plugin `FEEL / SPECS` rocker toggle.

## Wave 1 Plugins (`v0.3.2`)

| Plugin | Code | ID | Provenance | Topology |
| --- | --- | --- | --- | --- |
| **Passive Aggressive** | `PA-4P` | `ai.songpilot.passive-aggressive` | Original Analytical Voicing | 4-band parallel passive tube mastering EQ with coupled bells, resonant shelves, and 4x oversampled tube stage |
| **Panic Attack** | `PK-1N` | `ai.songpilot.panic-attack` | Original Analytical Voicing | Fast VCA/opto vocal & drum compressor with emotional ratio ladder (`Fine` to `FULL PANIC`), harmonic modes, and All-In Crush |
| **Uncultured** | `UC-2T` | `ai.songpilot.uncultured` | Original Analytical Voicing | Dual-channel all-tube triode/pentode harmonic saturator (`Smooth` / `Crunch` / `Raw`, starved-to-overfed bias, overdrive) |
| **Red Tape** | `RT-MB` | `ai.songpilot.red-tape` | Public Literature Model | Auto-compensated magnetic tape AC bias saturator with 4x hysteresis and HF pre-emphasis |

## Wave 2 Plugins (`v0.3.2`)

| Plugin | Code | ID | Provenance | Topology |
| --- | --- | --- | --- | --- |
| **Dead Weight** | `DW-3L` | `ai.songpilot.dead-weight` | Original Analytical Voicing | 3-band stereo passive inductor mastering EQ with reciprocal low shelf, proportional-Q mid bell, and contour filters |
| **Heavy Cream** | `HC-2M` | `ai.songpilot.heavy-cream` | Original Analytical Voicing | Stereo mastering EQ + VCA bus compressor with pre/post order swap and Auto release |
| **Glue Factory** | `GF-BV` | `ai.songpilot.glue-factory` | Public Schematic & Literature | Stereo VCA mix & drum bus compressor with sidechain HPF and dual-RC Auto release |
| **Short Fuse** | `SF-FL` | `ai.songpilot.short-fuse` | Public Schematic & Literature | Dual-channel fast feedback FET limiting amplifier with all-buttons Detonate slam mode |
| **Low Blow** | `LB-PE` | `ai.songpilot.low-blow` | Public Schematic & Literature | Passive tube program equalizer with simultaneous low boost + cut ladder interaction and inductor air bell |
| **Blue Collar** | `BC-OL` | `ai.songpilot.blue-collar` | Public Schematic & Literature | Electro-optical vocal leveling amplifier with RMS detector and dual-stage release |
| **Channel Nine** | `CN-3C` | `ai.songpilot.channel-nine` | Public Schematic & Literature | Class-A 3-band console equalizer with stepped preamp, resonant low shelf, and inductor mid coil |

## How They're Built (Open DSP Provenance)

Every plugin in this repository is 100% clean-room MIT Rust with zero GPL/AGPL code copied and zero third-party affiliations:

- **6 Public Schematic & Literature Models** (`Low Blow`, `Glue Factory`, `Short Fuse`, `Blue Collar`, `Channel Nine`, `Red Tape`): Built from classical circuit equations and published academic DSP research:
  - Passive simultaneous boost/cut program EQ topology: Barrera et al., *"Modeling a Passive Tube Program Equalizer with Wave Digital Filters"*, SMC 2024 ([UPF repository](https://repositori.upf.edu/server/api/core/bitstreams/a5b72470-a1f4-4020-a42e-670709310c85/content)).
  - Dual-RC bus compressor Auto release (`91k || 0.47 uF` in series with `750k || 6.8 uF`, ~42.8 ms fast / ~5.1 s slow): Gu et al., DAFx25 ([PDF](https://dafx25.dii.univpm.it/wp-content/uploads/2025/09/DAFx25_paper_13.pdf)) and Thompson & Heilemann, DAFx26 ([arXiv:2606.18573](https://arxiv.org/pdf/2606.18573)).
  - Magnetic tape AC-bias hysteresis & playback loss equations: Chowdhury, DAFx-19 ([PDF](https://ccrma.stanford.edu/~jatin/420/tape/TapeModel_DAFx.pdf)) (math reference only; zero GPL code reused).
  - Dual-stage electro-optical cell release modeling: Simionato & Fasciani, 2024 ([arXiv:2408.12549](https://arxiv.org/pdf/2408.12549)) and Eichas, SPIE ([PDF](https://www.hsu-hh.de/ant/wp-content/uploads/sites/699/2017/10/Eichas-Modeling-of-an-optocoupler-based-audio-dynamic-range-control-circuit-99480W.pdf)).
  - Classical feedback FET limiting (20 to 800 us attack, 50 to 1100 ms release) and Class-A inductor console EQ (fixed 12 kHz high shelf, 18 dB/oct HPF) topologies from public engineering literature.
- **5 Original Analytical Voicings** (`Passive Aggressive`, `Panic Attack`, `Uncultured`, `Dead Weight`, `Heavy Cream`): Clean-room analytical Rust DSP voiced by ear for modern mixing. They are inspired by classic analog workflows and are not modeled from, measured against, or affiliated with any third-party hardware unit.

Official release binaries are **unsigned** (ad-hoc signed on macOS, not notarized; unsigned on Windows). Every release ships `SHA256SUMS` / `SHA256SUMS.txt` alongside macOS quarantine and Windows SmartScreen instructions.

Every plugin supports toggling parameter readouts between:
- **FEEL mode** (default): plain-English musical labels.
- **SPECS mode**: engineering units (dB, Hz, %, ms, ratios).

Real-DAW scan and render verification (REAPER 7.86 Linux + `clap-validator 0.4.1`) is documented in [docs/daw-verification.md](docs/daw-verification.md).

## Workspace Layout

- `crates/sp-dsp`: Shared real-time-safe DSP primitives (64-bit TDF-II biquads, 18 dB/oct cascades, 4x polyphase half-band oversampler, asymmetric tube/transformer stage, smoothers).
- `crates/sp-gui`: Shared Monument Champagne native embedded DAW GUI renderer (`baseview` + `softbuffer` + `tiny-skia` + `fontdue`, `clack-extensions::gui`).
- `crates/passive-aggressive-dsp` / `crates/passive-aggressive`: Mastering EQ DSP engine, `pa-render` CLI, and CLAP/VST3/AUv2 wrapper.
- `crates/panic-attack-dsp` / `crates/panic-attack`: Compressor DSP engine, `pa-comp-render` CLI, and CLAP/VST3/AUv2 wrapper.
- `crates/uncultured-dsp` / `crates/uncultured`: All-tube saturator DSP engine, `uc-render` CLI, and CLAP/VST3/AUv2 wrapper.
- `crates/red-tape-dsp` / `crates/red-tape`: Magnetic tape bias DSP engine, `rt-render` CLI, and CLAP/VST3/AUv2 wrapper.
- `crates/dead-weight-dsp` / `crates/dead-weight`: Passive inductor mastering EQ DSP engine, `dw-render` CLI, and wrapper.
- `crates/heavy-cream-dsp` / `crates/heavy-cream`: Tube mastering EQ + VCA bus compressor DSP engine, `hc-render` CLI, and wrapper.
- `crates/glue-factory-dsp` / `crates/glue-factory`: Stereo VCA bus compressor DSP engine, `gf-render` CLI, and wrapper.
- `crates/short-fuse-dsp` / `crates/short-fuse`: Dual-channel FET limiting amplifier DSP engine, `sf-render` CLI, and wrapper.
- `crates/low-blow-dsp` / `crates/low-blow`: Passive tube program EQ DSP engine, `lb-render` CLI, and wrapper.
- `crates/blue-collar-dsp` / `crates/blue-collar`: Electro-optical leveling amplifier DSP engine, `bc-render` CLI, and wrapper.
- `crates/channel-nine-dsp` / `crates/channel-nine`: Class-A 3-band console EQ DSP engine, `cn-render` CLI, and wrapper.
- `crates/songpilot-manager`: Lightweight cross-platform installer, SHA-256 verifier, and OS update notifier.
- `design/faceplates/`: Standalone interactive Monument Champagne HTML faceplates.
- `packaging/`: Cross-distro Linux bundler, zero-sudo `install.sh`, `nfpm.yaml` (`.deb`, `.rpm`, Arch/Omarchy `.pkg.tar.zst`), and Arch `PKGBUILD`s.
- `scripts/check_licenses.py`: Audits `Cargo.lock` metadata and bundled VST3 SDK license terms to enforce pure permissive licensing.

## Build & Test

Requires Rust `1.100.1` (pinned in `.mise.toml`):

```bash
cargo test --workspace
cargo build --release --workspace
python3 scripts/check_licenses.py
```

Verify exported CLAP and VST3 entrypoints on Linux:

```bash
nm -D target/release/libpassive_aggressive.so target/release/libpanic_attack.so \
  target/release/libuncultured.so target/release/libred_tape.so \
  target/release/libdead_weight.so target/release/libheavy_cream.so \
  target/release/libglue_factory.so target/release/libshort_fuse.so \
  target/release/liblow_blow.so target/release/libblue_collar.so \
  target/release/libchannel_nine.so | grep -E "clap_entry|GetPluginFactory"
```

## Install

### Recommended: SongPilot Audio Manager

Download **SongPilot Audio Manager** from [songpilot.ai/plugins](https://songpilot.ai/plugins) or [GitHub Releases](https://github.com/SongPilotAI/songpilot-plugins/releases/latest) to install and update all 11 plugins in one click across **macOS Universal**, **Windows x64**, **Linux**, and **Arch / Omarchy**, with SHA-256 checksum verification, native OS update notifications, and zero account required.

### Direct Archives

- **Linux / Omarchy (zero sudo):**
  ```bash
  ./packaging/linux/bundle.sh && ./dist/linux/install.sh
  ```
  Pre-built `.tar.gz`, `.deb`, `.rpm`, and Arch/Omarchy `.pkg.tar.zst` bundles ship on every tagged release alongside `SHA256SUMS` and `SHA256SUMS.txt`.
- **macOS Universal (`arm64` + `x86_64`):** `songpilot-plugins-<ver>-macos-universal.zip` (CLAP, VST3, and AUv2 `.component` bundles validated with Apple `auval`; unsigned (ad-hoc signed, not notarized); if macOS prompts, run `xattr -dr com.apple.quarantine` on the extracted folder).
- **Windows x64:** `songpilot-plugins-<ver>-windows-x86_64.zip` (CLAP + VST3 portable archive; unsigned; if Windows SmartScreen prompts, click More info, then Run anyway).

See [docs/distribution.md](docs/distribution.md) for packaging details and [docs/code-signing.md](docs/code-signing.md) for optional self-hosted CI signing hooks (dormant in official releases, which ship unsigned).

## License

MIT: see [LICENSE](LICENSE). Official free & open-source plugin line by [SongPilot](https://songpilot.ai) · [songpilot.ai/plugins](https://songpilot.ai/plugins).
