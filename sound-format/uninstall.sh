#!/bin/sh
# Removes the Sound Format page and puts every device back to automatic.
# Run as your normal user, not root: sh uninstall.sh
set -eu
[ "$(id -u)" -ne 0 ] || { echo "Run as your normal user, not with sudo." >&2; exit 1; }

sudo pacman -R plasma-sound-format

CONFIG=${XDG_CONFIG_HOME:-$HOME/.config}
rm -f "$CONFIG/soundformatrc" "$CONFIG/wireplumber/wireplumber.conf.d/90-sound-format.conf"
if systemctl --user restart wireplumber.service; then
    echo "Removed. Your sound devices use automatic formats again."
else
    echo "Removed. Restart the computer to put your sound devices back to automatic formats."
fi
