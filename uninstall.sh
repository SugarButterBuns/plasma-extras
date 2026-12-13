#!/bin/sh
# Removes Plasma Extras add-ons. Asks about each one first.
# Run as your normal user, not root: sh uninstall.sh
set -eu
[ "$(id -u)" -ne 0 ] || { echo "Run this without sudo: sh uninstall.sh" >&2; exit 1; }
DIR=$(cd "$(dirname "$0")" && pwd)
FOUND=no
STATUS=0

# offer <name> <command...>: asks, then runs the add-on's own uninstaller
offer() {
    name=$1
    shift
    FOUND=yes
    printf 'Remove "%s" and go back to how KDE Plasma normally is? [y/N] ' "$name"
    read -r answer || { echo; exit 1; }
    case $answer in
    [Yy]*) "$@" || { echo "$name wasn't fully removed. The reason is in the messages above." >&2; STATUS=1; } ;;
    *) echo "Kept." ;;
    esac
    echo
}

[ ! -e /usr/local/bin/lockscreen-noblur-apply ] || offer "Lock screen" sudo sh "$DIR/lockscreen-noblur/uninstall.sh"
! pacman -Qq plasma-sound-format >/dev/null 2>&1 || offer "Sound Format" sh "$DIR/sound-format/uninstall.sh"
[ ! -e /usr/local/bin/plasma-login-custom-rebuild ] || offer "Login screen" sh "$DIR/plasma-login-custom/uninstall.sh"

[ "$FOUND" = yes ] || echo "None of the add-ons are installed."
exit "$STATUS"
