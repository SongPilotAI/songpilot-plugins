#!/bin/sh
# Stage Linux CLAP + VST3 bundles for all SongPilot audio plugins into dist/linux.
set -eu

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
REPO_ROOT=$(CDPATH= cd -- "$SCRIPT_DIR/../.." && pwd)

RELEASE_DIR="$REPO_ROOT/target/release"
OUT_DIR="$REPO_ROOT/dist/linux"
TARBALL=""
VERSION=""

PLUGINS="
libpassive_aggressive.so:PassiveAggressive
libpanic_attack.so:PanicAttack
libuncultured.so:Uncultured
libred_tape.so:RedTape
libdead_weight.so:DeadWeight
libheavy_cream.so:HeavyCream
libglue_factory.so:GlueFactory
libshort_fuse.so:ShortFuse
liblow_blow.so:LowBlow
libblue_collar.so:BlueCollar
libchannel_nine.so:ChannelNine
"

usage() {
    cat <<'EOF'
Usage: bundle.sh [options]

Options:
  --release-dir <dir>   Directory containing compiled plugin .so files (default: target/release)
  --out-dir <dir>       Staging output directory (default: dist/linux)
  --tarball <path>      Optional path to write a .tar.gz archive of --out-dir
  --version <ver>       Optional version label written into bundle metadata
  -h, --help            Show this help message
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        --release-dir)
            RELEASE_DIR="$2"
            shift 2
            ;;
        --out-dir)
            OUT_DIR="$2"
            shift 2
            ;;
        --tarball)
            TARBALL="$2"
            shift 2
            ;;
        --version)
            VERSION="$2"
            shift 2
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "bundle.sh: unknown argument: $1" >&2
            usage >&2
            exit 1
            ;;
    esac
done

if [ -z "$VERSION" ]; then
    VERSION=$(awk -F'"' '/^version[[:space:]]*=/{print $2; exit}' "$REPO_ROOT/Cargo.toml" || true)
    if [ -z "$VERSION" ]; then
        VERSION="0.2.2"
    fi
fi

UNAME_M=$(uname -m)
case "$UNAME_M" in
    x86_64|amd64)
        VST3_ARCH="x86_64-linux"
        ;;
    aarch64|arm64)
        VST3_ARCH="aarch64-linux"
        ;;
    *)
        echo "bundle.sh: unsupported architecture: $UNAME_M" >&2
        exit 1
        ;;
esac

rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR/clap" "$OUT_DIR/vst3"

COUNT=0
for entry in $PLUGINS; do
    SO_NAME=${entry%%:*}
    BUNDLE_NAME=${entry#*:}
    SO_PATH="$RELEASE_DIR/$SO_NAME"
    if [ ! -f "$SO_PATH" ]; then
        echo "bundle.sh: missing plugin binary: $SO_PATH" >&2
        echo "Build it first with: cargo build --release --workspace" >&2
        exit 1
    fi
    install -m 0755 "$SO_PATH" "$OUT_DIR/clap/${BUNDLE_NAME}.clap"
    mkdir -p "$OUT_DIR/vst3/${BUNDLE_NAME}.vst3/Contents/$VST3_ARCH"
    install -m 0755 "$SO_PATH" "$OUT_DIR/vst3/${BUNDLE_NAME}.vst3/Contents/$VST3_ARCH/${BUNDLE_NAME}.so"
    COUNT=$((COUNT + 1))
done

install -m 0755 "$SCRIPT_DIR/install.sh" "$OUT_DIR/install.sh"
install -m 0644 "$REPO_ROOT/LICENSE" "$OUT_DIR/LICENSE"
install -m 0644 "$REPO_ROOT/README.md" "$OUT_DIR/README.md"
printf '%s\n' "$VERSION" > "$OUT_DIR/VERSION"

echo "Staged $COUNT SongPilot plugins v$VERSION ($VST3_ARCH) in $OUT_DIR"

if [ -n "$TARBALL" ]; then
    mkdir -p "$(dirname -- "$TARBALL")"
    tar -C "$OUT_DIR" -czf "$TARBALL" .
    echo "Wrote archive: $TARBALL"
fi
