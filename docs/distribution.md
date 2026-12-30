# Plugin Downloads & Website Distribution

`songpilot-plugins` is an official **SongPilot** product line: free, open-source (MIT) audio plugins built as organic brand awareness for [SongPilot](https://songpilot.ai). End users can download every plugin directly from **songpilot.ai** with no account required, or install and receive update alerts through the optional **SongPilot Audio Manager**.

## Branding & Product-Line Direction

- **Official SongPilot product line:** Free and open source under MIT, built as organic value for artists and engineers using SongPilot.
- **Faceplate maker's mark:** Every plugin faceplate carries a small, tasteful SongPilot winged-note medallion styled as a boutique maker's mark, never a banner ad.
- **About screen, repo, and download page:** Every plugin's About screen links back to `https://songpilot.ai`, and both the GitHub repo and `songpilot.ai/plugins` carry clear SongPilot branding and links.
- **Hero visual direction:** Warm brushed Monument Champagne faceplate with fluted bakelite and brass knobs, chosen so each plugin reads like a physical piece of studio hardware with crisp contrast against dark feeds and `songpilot.ai`.
- **Core rules:** 100% free MIT open source, direct downloads with no account required, original names, original own-spin faceplates (zero third-party hardware trademarks or copied graphics), zero geographic claims, lead with the faceplate and sound.

## Website Download Page (`songpilot-web`)

Dedicated Astro route group in `songpilot-web`:

- `src/pages/plugins/index.astro`: catalog page listing all free SongPilot plugins, OS-aware download options (Audio Manager primary CTA + direct plugin bundles), **FEEL** mode faceplate previews, and direct links to SongPilot and GitHub.
- `src/pages/plugins/<slug>.astro`: plugin detail page featuring:
  - Interactive **FEEL / SPECS** faceplate.
  - Phase-locked, loudness-matched Dry / Real Hardware / Plugin audio demos.
  - Hardware measurement overlay graphs (frequency response, error curve, harmonics).
  - Direct downloads:
    - **macOS (Universal Apple Silicon + Intel):** `.zip` bundling **CLAP + VST3 + AUv2** (Apple `auval`-validated).
    - **Windows (x64):** `.zip` bundling **CLAP + VST3**.
    - **Linux (native packages + universal installer):**
      - **Generic Linux (`.tar.gz`, zero sudo):** `curl` + `install.sh` (installs to `~/.clap` and `~/.vst3` by default, or `/usr/lib/{clap,vst3}` with `--system`).
      - **Arch Linux & Omarchy:** prebuilt `.pkg.tar.zst` download (`sudo pacman -U songpilot-plugins-*.pkg.tar.zst`).
      - **Debian / Ubuntu / Pop!_OS / Mint:** `.deb` (`sudo apt install ./songpilot-plugins_*.deb`).
      - **Fedora / RHEL / openSUSE:** `.rpm` (`sudo dnf install ./songpilot-plugins-*.rpm`).
  - Link to source code and MIT license on GitHub.

## Hosting & Release Manifest

- Direct archives and installers are hosted on **GitHub Releases** (`.../releases/download/v<ver>/...`).
- `songpilot-web` serves `public/plugins/manifest.json` (version, release URL, per-OS artifact URLs, file sizes, SHA-256 checksums) for SongPilot Audio Manager.

## CI, Validation & Signing Pipeline

Workflow: `.github/workflows/release.yml`, triggered on tags matching `v*.*.*`:

1. Cross-OS build matrix: macOS Universal (`arm64` + `x86_64`), Windows `x86_64`, Linux `x86_64`.
2. Automated checks on every build:
   - `cargo test --workspace`
   - `python3 scripts/check_licenses.py` (pure permissive / zero GPL/AGPL)
   - `clap-validator` on Linux and Apple `auval` on macOS
   - Trademark hygiene grep across `crates/`, `packaging/`, and UI assets
3. Linux packaging from the release build via `packaging/linux/bundle.sh` + [nFPM](https://nfpm.goreleaser.com/) (`packaging/nfpm.yaml` and `packaging/nfpm-manager.yaml`), emitting `.tar.gz`, `.deb`, `.rpm`, and Arch/Omarchy `.pkg.tar.zst`.
4. Official releases ship unsigned (ad-hoc signed on macOS, not notarized; unsigned on Windows). Optional dormant CI signing hooks skip cleanly whenever signing secrets are absent (see `docs/code-signing.md`).
5. Publish versioned archives, `SHA256SUMS`, `SHA256SUMS.txt`, and `manifest.json` to GitHub Releases.

## Hardware Calibration Factory Roadmap

`Passive Aggressive` established the reusable calibration pipeline:

1. **Shared DSP core (`crates/sp-dsp`)**: 64-bit TDF-II filters, polyphase oversampling, nonlinear tube/transformer stages, parameter smoothers, and dynamics primitives.
2. **Reusable measurement reels (`bench/`)**: EQ/harmonic reel plus shared dynamics/compression/saturation reel.
3. **Standardized shipping flow**: capture (~10-15 min per unit) -> automated offline analysis & error-overlay graph -> pure-MIT Rust DSP + CLAP/VST3/AUv2 wrapper + native `sp-gui` faceplate -> tagged CI release -> `songpilot.ai/plugins`.
