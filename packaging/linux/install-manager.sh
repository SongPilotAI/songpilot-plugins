#!/bin/sh
# Install or uninstall SongPilot Audio Manager on Linux / Omarchy.
set -eu

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
MODE="user"
UNINSTALL=0
INSTALL_PLUGINS=1

usage() {
    cat <<'EOF'
Usage: install-manager.sh [options]

Installs SongPilot Audio Manager, enables daily update notifications, and
installs or updates all 11 SongPilot audio plugins.
By default installs to ~/.local/bin/songpilot-audio-manager (no sudo required).

Options:
  --system         Install system-wide to /usr/local/bin and /usr/share/applications
  --manager-only   Install only SongPilot Audio Manager without installing plugins
  --uninstall      Remove SongPilot Audio Manager and disable update notifications
  -h, --help       Show this help message
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        --system) MODE="system"; shift ;;
        --manager-only) INSTALL_PLUGINS=0; shift ;;
        --uninstall) UNINSTALL=1; shift ;;
        -h|--help) usage; exit 0 ;;
        *) echo "install-manager.sh: unknown argument: $1" >&2; usage >&2; exit 1 ;;
    esac
done

if [ "$MODE" = "system" ]; then
    BIN_DIR="/usr/local/bin"
    APP_DIR="/usr/share/applications"
else
    BIN_DIR="$HOME/.local/bin"
    APP_DIR="$HOME/.local/share/applications"
fi

BIN_PATH="$BIN_DIR/songpilot-audio-manager"
DESKTOP_PATH="$APP_DIR/songpilot-audio-manager.desktop"

if [ "$UNINSTALL" -eq 1 ]; then
    if [ -x "$BIN_PATH" ]; then
        "$BIN_PATH" schedule disable >/dev/null 2>&1 || true
    fi
    rm -f "$BIN_PATH" "$DESKTOP_PATH"
    echo "Removed SongPilot Audio Manager."
    exit 0
fi

SRC_BIN="$SCRIPT_DIR/songpilot-audio-manager"
if [ ! -f "$SRC_BIN" ]; then
    echo "install-manager.sh: missing binary: $SRC_BIN" >&2
    exit 1
fi

mkdir -p "$BIN_DIR" "$APP_DIR"
install -m 0755 "$SRC_BIN" "$BIN_PATH"

cat > "$DESKTOP_PATH" <<EOF
[Desktop Entry]
Type=Application
Name=SongPilot Audio Manager
Comment=Install and update SongPilot free audio plugins
Exec=$BIN_PATH ui
Icon=audio-card
Terminal=false
Categories=AudioVideo;Audio;Music;
EOF

"$BIN_PATH" schedule enable >/dev/null 2>&1 || true

echo "Installed SongPilot Audio Manager to $BIN_PATH"
echo "Launcher entry created at $DESKTOP_PATH"

if [ "$INSTALL_PLUGINS" -eq 1 ]; then
    echo "Installing or updating all 11 SongPilot audio plugins..."
    if [ "$MODE" = "system" ]; then
        "$BIN_PATH" install --system
    else
        "$BIN_PATH" install
    fi
fi

echo "Launch it with: songpilot-audio-manager ui"
