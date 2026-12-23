#!/bin/sh
# User-level BootSwitch desktop uninstaller. Never uses sudo.
set -eu

BIN_DIR="$HOME/.local/bin"
DATA_DIR="$HOME/.local/share"
ICONS_BASE="$DATA_DIR/icons/hicolor"
APPS_DIR="$DATA_DIR/applications"

rm -f "$BIN_DIR/bootswitch"
rm -f "$APPS_DIR/bootswitch.desktop"
rm -f "$ICONS_BASE/scalable/apps/bootswitch.svg"
for size in 512 256 128 64 48; do
    rm -f "$ICONS_BASE/${size}x${size}/apps/bootswitch.png"
done

if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$ICONS_BASE" >/dev/null 2>&1 || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$APPS_DIR" >/dev/null 2>&1 || true
fi
if command -v kbuildsycoca6 >/dev/null 2>&1; then
    kbuildsycoca6 --noincremental >/dev/null 2>&1 || true
fi

echo "Removed BootSwitch user-level desktop files"
