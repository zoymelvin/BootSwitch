#!/bin/sh
# User-level BootSwitch desktop installer. Never uses sudo.
set -eu

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
ROOT=$(CDPATH= cd -- "$SCRIPT_DIR/.." && pwd)

BIN_SRC="$ROOT/target/release/bootswitch"
ICON_DIR="$ROOT/assets/icons"
BIN_DIR="$HOME/.local/bin"
DATA_DIR="$HOME/.local/share"
ICONS_BASE="$DATA_DIR/icons/hicolor"
APPS_DIR="$DATA_DIR/applications"
DESKTOP="$APPS_DIR/bootswitch.desktop"

if [ ! -f "$BIN_SRC" ]; then
    echo "error: release binary missing: $BIN_SRC" >&2
    echo "build it first with: cargo build --release" >&2
    exit 1
fi
for size in 512 256 128 64 48; do
    if [ ! -f "$ICON_DIR/bootswitch-$size.png" ]; then
        echo "error: icon missing: $ICON_DIR/bootswitch-$size.png" >&2
        exit 1
    fi
done
if [ ! -f "$ICON_DIR/bootswitch.svg" ]; then
    echo "error: icon missing: $ICON_DIR/bootswitch.svg" >&2
    exit 1
fi

mkdir -p "$BIN_DIR" "$APPS_DIR" "$ICONS_BASE/scalable/apps"
cp "$BIN_SRC" "$BIN_DIR/bootswitch"
chmod 755 "$BIN_DIR/bootswitch"

for size in 512 256 128 64 48; do
    dir="$ICONS_BASE/${size}x${size}/apps"
    mkdir -p "$dir"
    cp "$ICON_DIR/bootswitch-$size.png" "$dir/bootswitch.png"
    chmod 644 "$dir/bootswitch.png"
done
cp "$ICON_DIR/bootswitch.svg" "$ICONS_BASE/scalable/apps/bootswitch.svg"
chmod 644 "$ICONS_BASE/scalable/apps/bootswitch.svg"

cat > "$DESKTOP" <<EOF
[Desktop Entry]
Type=Application
Name=BootSwitch
Comment=UEFI Boot Manager
Exec=$BIN_DIR/bootswitch
Icon=bootswitch
Terminal=false
Categories=System;Utility;
StartupWMClass=bootswitch
EOF
chmod 644 "$DESKTOP"

if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$ICONS_BASE" >/dev/null 2>&1 || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$APPS_DIR" >/dev/null 2>&1 || true
fi
if command -v kbuildsycoca6 >/dev/null 2>&1; then
    kbuildsycoca6 --noincremental >/dev/null 2>&1 || true
fi

echo "Installed BootSwitch to $BIN_DIR/bootswitch"
echo "Installed desktop entry to $DESKTOP"
