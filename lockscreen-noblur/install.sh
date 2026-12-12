#!/bin/sh
# Installs the lock screen patch and its pacman hook. Usage: sudo sh install.sh
set -eu
[ "$(id -u)" -eq 0 ] || { echo "Run with sudo: sudo sh install.sh" >&2; exit 1; }
cd "$(dirname "$0")"

install -Dm644 -t /usr/local/share/lockscreen-noblur NoBlurFader.qml CustomClock.qml
install -Dm755 lockscreen-noblur-apply /usr/local/bin/lockscreen-noblur-apply
install -Dm644 zz-lockscreen-noblur.hook /etc/pacman.d/hooks/zz-lockscreen-noblur.hook
[ -f /etc/lockscreen-noblur.conf ] || install -m644 lockscreen-noblur.conf /etc/lockscreen-noblur.conf

# Older versions of this patch edited Plasma's files in place; reinstall
# Plasma's originals first so the new version starts clean.
OLD=/usr/share/plasma/shells/org.kde.plasma.desktop/contents/lockscreen
if [ -f "$OLD/NoBlurFader.qml" ]; then
    rm -f "$OLD/NoBlurFader.qml" "$OLD/SecondsClock.qml" "$OLD/CustomClock.qml"
    pacman -S plasma-desktop
fi

/usr/local/bin/lockscreen-noblur-apply
echo "Done. Press Meta+L to see it."
