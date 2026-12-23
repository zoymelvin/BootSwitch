#!/bin/sh
set -eu

HELPER_PATH="/usr/local/bin/bootswitch-helper"
SUDOERS_PATH="/etc/sudoers.d/bootswitch"

# Must be root
if [ "$(id -u)" -ne 0 ]; then
    echo "Error: uninstall-helper.sh must be run as root" >&2
    exit 1
fi

# Remove helper script
if [ -f "$HELPER_PATH" ]; then
    rm -f "$HELPER_PATH"
    echo "Removed $HELPER_PATH"
else
    echo "Helper not found at $HELPER_PATH"
fi

# Remove sudoers rule
if [ -f "$SUDOERS_PATH" ]; then
    rm -f "$SUDOERS_PATH"
    echo "Removed $SUDOERS_PATH"
else
    echo "Sudoers rule not found at $SUDOERS_PATH"
fi

echo "Uninstallation complete"