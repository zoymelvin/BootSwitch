#!/bin/sh
set -eu

HELPER_SRC="$(dirname "$0")/bootswitch-helper"
HELPER_DST="/usr/local/bin/bootswitch-helper"
SUDOERS_PATH="/etc/sudoers.d/bootswitch"

if [ "$(id -u)" -ne 0 ]; then
    echo "Error: install-helper.sh must be run as root" >&2
    exit 1
fi

if [ -z "${SUDO_USER:-}" ] || [ "$SUDO_USER" = "root" ]; then
    echo "Error: run via sudo from a regular user account" >&2
    exit 1
fi

if [ ! -f "$HELPER_SRC" ]; then
    echo "Error: helper source not found at $HELPER_SRC" >&2
    exit 1
fi

install -o root -g root -m 0755 "$HELPER_SRC" "$HELPER_DST"

cat > "$SUDOERS_PATH" << EOF
$SUDO_USER ALL=(root) NOPASSWD: /usr/local/bin/bootswitch-helper set-next [0-9A-Fa-f][0-9A-Fa-f][0-9A-Fa-f][0-9A-Fa-f]
$SUDO_USER ALL=(root) NOPASSWD: /usr/local/bin/bootswitch-helper clear-next
$SUDO_USER ALL=(root) NOPASSWD: /usr/local/bin/bootswitch-helper reboot
EOF

chown root:root "$SUDOERS_PATH"
chmod 0440 "$SUDOERS_PATH"

if ! visudo -cf "$SUDOERS_PATH"; then
    echo "Error: visudo validation failed, removing $SUDOERS_PATH" >&2
    rm -f "$SUDOERS_PATH"
    exit 1
fi

echo "Installed $HELPER_DST (root:root 0755)"
echo "Wrote $SUDOERS_PATH (root:root 0440) for $SUDO_USER"