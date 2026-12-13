#!/bin/sh
# Builds and installs the Sound Format page for System Settings, or updates it.
# Run as your normal user, not root: sh install.sh
set -eu
[ "$(id -u)" -ne 0 ] || { echo "Run as your normal user, not with sudo." >&2; exit 1; }
cd "$(dirname "$0")"

sudo pacman -S --needed base-devel

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
BUILDDIR=$WORK PKGDEST=$WORK makepkg -sif || {
    echo "Not installed. If it says a KDE package is too old, update your system (sudo pacman -Syu) and try again." >&2
    exit 1
}
echo "Done. Open System Settings > Sound Format (reopen System Settings if it's open)."
