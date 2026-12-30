#!/bin/sh
# Install or uninstall SongPilot Linux audio plugins (CLAP & VST3).
set -eu

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

MODE="user"
PREFIX=""
FORMATS="clap,vst3"
UNINSTALL=0
NAMES="PassiveAggressive PanicAttack Uncultured RedTape DeadWeight HeavyCream GlueFactory ShortFuse LowBlow BlueCollar ChannelNine"

usage() {
    cat <<'EOF'
Usage: install.sh [options]

Installs SongPilot CLAP and VST3 plugins bundled alongside this script:
  Passive Aggressive, Panic Attack, Uncultured, Red Tape, Dead Weight,
  Heavy Cream, Glue Factory, Short Fuse, Low Blow, Blue Collar, and Channel Nine.
By default installs into $HOME/.clap and $HOME/.vst3 (no sudo required).

Options:
  --system          Install system-wide to /usr/lib/clap and /usr/lib/vst3
  --prefix <dir>    Install into <dir>/clap and <dir>/vst3
  --formats <csv>   Comma-separated subset of clap,vst3 (default: clap,vst3)
  --uninstall       Remove installed SongPilot plugin bundles
  -h, --help        Show this help message
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        --system)
            MODE="system"
            shift
            ;;
        --prefix)
            MODE="prefix"
            PREFIX="$2"
            shift 2
            ;;
        --formats)
            FORMATS="$2"
            shift 2
            ;;
        --uninstall)
            UNINSTALL=1
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "install.sh: unknown argument: $1" >&2
            usage >&2
            exit 1
            ;;
    esac
done

case "$MODE" in
    user)
        CLAP_DIR="$HOME/.clap"
        VST3_DIR="$HOME/.vst3"
        ;;
    system)
        CLAP_DIR="/usr/lib/clap"
        VST3_DIR="/usr/lib/vst3"
        ;;
    prefix)
        if [ -z "$PREFIX" ]; then
            echo "install.sh: --prefix requires a directory" >&2
            exit 1
        fi
        CLAP_DIR="$PREFIX/clap"
        VST3_DIR="$PREFIX/vst3"
        ;;
esac

WANT_CLAP=0
WANT_VST3=0
OLD_IFS=$IFS
IFS=','
for fmt in $FORMATS; do
    case "$fmt" in
        clap) WANT_CLAP=1 ;;
        vst3) WANT_VST3=1 ;;
        "") ;;
        *)
            IFS=$OLD_IFS
            echo "install.sh: unsupported format '$fmt' (expected clap, vst3)" >&2
            exit 1
            ;;
    esac
done
IFS=$OLD_IFS

if [ "$UNINSTALL" -eq 1 ]; then
    for name in $NAMES; do
        if [ "$WANT_CLAP" -eq 1 ]; then
            rm -f "$CLAP_DIR/${name}.clap"
            echo "Removed: $CLAP_DIR/${name}.clap"
        fi
        if [ "$WANT_VST3" -eq 1 ]; then
            rm -rf "$VST3_DIR/${name}.vst3"
            echo "Removed: $VST3_DIR/${name}.vst3"
        fi
    done
    echo "Done. Rescan plugins in your DAW if it is currently open."
    exit 0
fi

for name in $NAMES; do
    if [ "$WANT_CLAP" -eq 1 ]; then
        SRC_CLAP="$SCRIPT_DIR/clap/${name}.clap"
        if [ ! -f "$SRC_CLAP" ]; then
            echo "install.sh: missing bundled CLAP plugin: $SRC_CLAP" >&2
            exit 1
        fi
        mkdir -p "$CLAP_DIR"
        install -m 0755 "$SRC_CLAP" "$CLAP_DIR/${name}.clap"
        echo "Installed CLAP: $CLAP_DIR/${name}.clap"
    fi

    if [ "$WANT_VST3" -eq 1 ]; then
        SRC_VST3="$SCRIPT_DIR/vst3/${name}.vst3"
        if [ ! -d "$SRC_VST3" ]; then
            echo "install.sh: missing bundled VST3 bundle: $SRC_VST3" >&2
            exit 1
        fi
        mkdir -p "$VST3_DIR"
        rm -rf "$VST3_DIR/${name}.vst3"
        cp -a "$SRC_VST3" "$VST3_DIR/${name}.vst3"
        echo "Installed VST3: $VST3_DIR/${name}.vst3"
    fi
done

echo "Done. Rescan plugins in your DAW to load SongPilot plugins."
