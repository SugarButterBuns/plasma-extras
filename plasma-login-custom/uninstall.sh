#!/bin/sh
# Puts the official Plasma Login Manager back and removes the rebuild command.
# Run as your normal user, not root: sh uninstall.sh
set -eu
[ "$(id -u)" -ne 0 ] || { echo "Run as your normal user, not with sudo." >&2; exit 1; }

# First, or it would print its reminder to rebuild
sudo rm -f /etc/pacman.d/hooks/zz-plasma-login-custom.hook
# Only when ours is installed: after an official update it's already the official one
[ ! -e /usr/share/plasma-login-custom/installed ] || sudo pacman -S plasma-login-manager
# Earlier versions of the build also installed a debug package
case $(pacman -Q plasma-login-manager-debug 2>/dev/null) in
*.99) sudo pacman -R plasma-login-manager-debug ;;
esac
sudo rm -rf /usr/local/share/plasma-login-custom /usr/local/bin/plasma-login-custom-rebuild
echo "Official login screen restored. You'll see it after you restart."
