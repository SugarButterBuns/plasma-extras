#!/bin/sh
# Installs or updates the Plasma Extras add-ons. Asks about each one first.
# Run as your normal user, not root: sh install.sh
set -eu

# Asks a yes/no question. $2 is the answer when you just press Enter (y or n).
ask() {
    if [ "$2" = y ]; then hint=Y/n; else hint=y/N; fi
    while :; do
        printf '%s [%s] ' "$1" "$hint"
        read -r answer || { echo; exit 1; }
        case ${answer:-$2} in
        [Yy]*) return 0 ;;
        [Nn]*) return 1 ;;
        esac
        echo "Please type y for yes or n for no."
    done
}

# offer <name> <yes if installed> <what it does>: succeeds if the user wants it
offer() {
    echo
    echo "$1"
    echo "  $3"
    if [ "$2" = yes ]; then ask "  You have this one. Update it?" y; else ask "  Install it?" n; fi
}

# run <name> <command...>: runs an installer and notes how it went
run() {
    name=$1
    shift
    echo
    echo "=== $name ==="
    if "$@"; then
        DONE="$DONE
  - $name"
    else
        FAILED="$FAILED
  - $name"
    fi
}

main() {
    [ "$(id -u)" -ne 0 ] || { echo "Run this without sudo: sh install.sh" >&2; exit 1; }
    command -v pacman >/dev/null || { echo "This only works on CachyOS, Arch and systems based on them." >&2; exit 1; }
    DIR=$(cd "$(dirname "$0")" && pwd)

    # Get the newest version first, if this folder came from "git clone"
    if [ -z "${PLASMA_EXTRAS_CHECKED:-}" ] && [ -d "$DIR/.git" ] && command -v git >/dev/null; then
        echo "Checking for a newer version..."
        git -C "$DIR" pull --quiet --ff-only || echo "Couldn't check, so using the version you have."
        PLASMA_EXTRAS_CHECKED=1 exec sh "$DIR/install.sh"
    fi

    LOGIN=no LOCK=no SOUND=no
    [ ! -e /usr/local/bin/plasma-login-custom-rebuild ] || LOGIN=yes
    [ ! -e /usr/local/bin/lockscreen-noblur-apply ] || LOCK=yes
    ! pacman -Qq plasma-sound-format >/dev/null 2>&1 || SOUND=yes

    echo
    echo "Plasma Extras has three add-ons. Pick the ones you want; nothing is installed"
    echo "until you've answered. Press Enter to take the answer in capitals."

    WANT_LOGIN=no WANT_LOCK=no WANT_SOUND=no
    case $(readlink /etc/systemd/system/display-manager.service || :) in
    */plasmalogin.service)
        ! offer "Login screen" "$LOGIN" "More settings for the screen where you log in after starting the computer." || WANT_LOGIN=yes ;;
    *)
        echo
        echo "Login screen: skipped, because this computer doesn't use Plasma Login Manager." ;;
    esac
    if [ -f /usr/share/plasma/shells/org.kde.plasma.desktop/contents/lockscreen/LockScreenUi.qml ]; then
        ! offer "Lock screen" "$LOCK" "No blur, and a clock with seconds in the top left, when you lock with Meta+L." || WANT_LOCK=yes
    else
        echo
        echo "Lock screen: skipped, because KDE Plasma's lock screen wasn't found."
    fi
    ! offer "Sound Format" "$SOUND" "A settings page to pick the bit depth and Hz of your headphones and speakers." || WANT_SOUND=yes

    if [ "$WANT_LOGIN$WANT_LOCK$WANT_SOUND" = nonono ]; then
        echo
        echo "Nothing to do."
        exit 0
    fi

    echo
    echo "Starting. This can take several minutes."
    echo "- If it asks for a password, type yours and press Enter. Nothing shows while you type."
    echo "- If it asks to proceed with the installation, press Enter."

    DONE='' FAILED=''
    [ "$WANT_LOCK" = no ] || run "Lock screen" sudo sh "$DIR/lockscreen-noblur/install.sh"
    [ "$WANT_SOUND" = no ] || run "Sound Format" sh "$DIR/sound-format/install.sh"
    [ "$WANT_LOGIN" = no ] || run "Login screen" sh "$DIR/plasma-login-custom/plasma-login-custom-rebuild"

    echo
    echo "=== Finished ==="
    [ -z "$DONE" ] || echo "Installed:$DONE"
    if [ -n "$FAILED" ]; then
        echo "Didn't install:$FAILED"
        echo "The reason is in the messages above. Updating your system often fixes it:"
        echo "  sudo pacman -Syu"
        echo "Then restart the computer and run this again."
        exit 1
    fi
    echo "What to do next:"
    [ "$WANT_LOCK" = no ] || echo "- Lock screen: press Meta+L (Meta is the Windows key) to see it."
    [ "$WANT_SOUND" = no ] || echo "- Sound: open System Settings > Sound Format. If System Settings is open, reopen it."
    [ "$WANT_LOGIN" = no ] || echo "- Login screen: choose your options in System Settings > Login Screen, click Apply, then restart."
}

main "$@"
