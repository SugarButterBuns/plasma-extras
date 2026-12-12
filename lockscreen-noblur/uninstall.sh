#!/bin/sh
# Removes the patch and restores Plasma's original lock screen. Usage: sudo sh uninstall.sh
set -eu
[ "$(id -u)" -eq 0 ] || { echo "Run with sudo: sudo sh uninstall.sh" >&2; exit 1; }

UI=/usr/share/plasma/shells/org.kde.plasma.desktop/contents/lockscreen/LockScreenUi.qml
DIR=/usr/local/share/lockscreen-noblur

if grep -qF '// patched by lockscreen-noblur' "$UI" 2>/dev/null; then
    cp "$DIR/LockScreenUi.qml.orig" "$UI"
fi
rm -rf "$DIR" /usr/local/bin/lockscreen-noblur-apply \
    /etc/pacman.d/hooks/zz-lockscreen-noblur.hook /etc/lockscreen-noblur.conf
echo "Original lock screen restored."
