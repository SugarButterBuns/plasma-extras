# Lock screen tweaks for KDE Plasma (CachyOS / Arch)

Changes Plasma's lock screen in ways it has no settings for:

- **No blur:** the wallpaper stays sharp when the password box appears.
- **Click or key to unlock:** you see only the wallpaper and clock until you click or
  press a key, like Windows 11. Moving the mouse doesn't bring up the password box.
- **Shorter timer:** the password box hides after 5 seconds instead of 10. It stays
  open while you're typing.
- **Lowered password box:** the profile picture, name and password box sit lower, so
  the middle of the wallpaper stays clear.
- **Top-left clock:** big hours and minutes, smaller faded seconds and AM/PM, and the
  date, with no panel behind it:

  ```
  3:45:12 PM
  Friday, December 11, 2026
  ```

## Install

Copy this folder to the CachyOS machine, then run:

```sh
sudo sh install.sh
```

Press Meta+L to see it, or preview without locking: `/usr/lib/kscreenlocker_greet --testing`

## Settings

Edit `/etc/lockscreen-noblur.conf`, then run `sudo lockscreen-noblur-apply`.

| Setting | Default | Plasma's own |
|---|---|---|
| `HIDE_SECONDS` | `5` (1-600) | `10` |
| `SHOW_ON_MOUSE_MOVE` | `no` | `yes` |
| `PASSWORD_BOX_LOWER` | `20` (% of screen height, 0-30) | `0` |
| `CLOCK_POSITION` | `topleft` | `center` |
| `SHOW_SECONDS` | `yes` | `no` |

Your settings are kept through Plasma updates and when you run `install.sh` again.

## How it works

`NoBlurFader.qml` (Plasma's wallpaper fader without the blur) and `CustomClock.qml`
are installed to `/usr/local/share/lockscreen-noblur`. `lockscreen-noblur-apply` saves
a copy of Plasma's original `LockScreenUi.qml` there, then edits a fresh copy of it each
run: it imports that folder, uses the two new components, and makes the small changes
for the settings above. A pacman hook reruns it whenever a Plasma update replaces the file.

If the patched lock screen ever fails to load, Plasma switches to its basic built-in
lock screen, so you can't get locked out.

## Uninstall

```sh
sudo sh uninstall.sh
```

This puts Plasma's original lock screen back and removes everything the patch installed.
