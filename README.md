# Plasma Extras

Login screen, lock screen and sound settings that KDE Plasma doesn't have.

Three independent add-ons for CachyOS (or any Arch-based system):

| Folder | Changes | What it adds |
|---|---|---|
| [`plasma-login-custom`](plasma-login-custom) | The **login screen** at boot (Plasma Login Manager) | Settings for the clock (seconds, position, size), the password box (when it shows, how long, how low) and wallpaper blur, in System Settings, plus a fix for the login wallpaper resetting |
| [`lockscreen-noblur`](lockscreen-noblur) | The **lock screen** (Meta+L, after sleep) | No blur, top-left clock with seconds and year, click or key to show the password box |
| [`sound-format`](sound-format) | **Sound settings** | A System Settings page to choose the bit depth and sample rate (Hz) of each sound device, like Windows has, with a test sound and a live monitor |

Install any of them; none needs the others.

This is an unofficial project, not made or supported by KDE, Arch or CachyOS. Please don't
report problems with it to them. It's made for Plasma Login Manager 6.8.4 and Plasma 6.8,
and tested on one CachyOS machine. It changes your login screen, lock screen and sound settings, so read the
scripts before running them, and see [Removing](#removing) for how to undo everything.

- **First time?** Follow [First-time install](#first-time-install).
- **Already installed an earlier version?** Follow [Updating from an earlier version](#updating-from-an-earlier-version).

## First-time install

### 1. Get the files onto CachyOS

Use one of these:

**In a browser:** open this repository on the CachyOS machine,
click **Code → Download ZIP**, and extract it in Dolphin (right-click → Extract → Extract
archive here). The extracted folder is named `plasma-extras-main`. Open it, then
press F4 (or right-click → Open Terminal Here) to get a terminal in it. Or type:

```sh
cd ~/Downloads/plasma-extras-main
```

**In a terminal:**

```sh
sudo pacman -S --needed git
git clone https://github.com/SugarButterBuns/plasma-extras.git
cd plasma-extras
```

Either way, your terminal is now in the downloaded folder. Run every command below from
there. `ls` should show `lockscreen-noblur`, `plasma-login-custom` and `sound-format`.

### 2. Login screen

As your normal user (not with sudo):

```sh
sh plasma-login-custom/plasma-login-custom-rebuild
```

It asks for your password when needed and takes a few minutes. It builds Plasma Login Manager
from KDE's official source with Arch's official recipe plus a small patch, then installs it.
Accept the install prompt for `plasma-login-manager ...-1.99`.

Check it installed: `pacman -Q plasma-login-manager` should end in `-1.99`.

The build is compiled for your CPU (x86-64, x86-64-v3, x86-64-v4 or znver4), matching your
CachyOS repositories. To choose one yourself, see
[CPU-optimized builds](plasma-login-custom/README.md#cpu-optimized-builds).

Then open **System Settings → Login Screen**, set the options below, click **Apply**, and reboot.
They start at Plasma's normal behavior.

| Option | What it does |
|---|---|
| **Show seconds** | Adds seconds to the clock |
| **Clock position** | Center, top left or top right |
| **Clock size** | 50% to 200% of the normal size |
| **Show when the mouse moves** | Untick it so only a click or a key press shows the password box |
| **Hide after** | Seconds before the password box hides (Plasma's normal is 10) |
| **Lower by** | Moves the password box down, up to 20% of the screen height |
| **Blur when the login prompt is shown** | Untick it to keep the wallpaper sharp |

### 3. Lock screen

```sh
sudo sh lockscreen-noblur/install.sh
```

Press Meta+L to see it, or preview without locking:

```sh
/usr/lib/kscreenlocker_greet --testing
```

Settings (timer, clock, password box position) are in `/etc/lockscreen-noblur.conf`;
after editing, run `sudo lockscreen-noblur-apply`.

### 4. Sound format page

As your normal user (not with sudo):

```sh
sh sound-format/install.sh
```

Then open **System Settings → Sound Format**, pick a format for each device, and click
**Apply**. More detail: [`sound-format/README.md`](sound-format/README.md)

## Updating from an earlier version

Your settings are kept: the login screen's in `/etc/plasmalogin.conf`, the lock screen's in
`/etc/lockscreen-noblur.conf`.

### 1. Get the new version

This project used to be called `plasma-login-custom`, so your old download may have that name.

**If you downloaded the ZIP:** delete the old folder first, so the new one doesn't mix with it:

```sh
rm -rf ~/Downloads/plasma-login-custom-main ~/Downloads/plasma-extras-main
```

Then download and extract the ZIP again as in [step 1 of the first-time install](#1-get-the-files-onto-cachyos),
and open a terminal in the new `plasma-extras-main` folder.

**If you cloned it:** open a terminal in your clone (`~/plasma-extras`, or
`~/plasma-login-custom` if it's older, if you cloned it from your home folder) and run:

```sh
git pull
```

### 2. Rebuild the login screen from the new download

```sh
sh plasma-login-custom/plasma-login-custom-rebuild
```

Run it from the download folder as shown, **not** as plain `plasma-login-custom-rebuild`. The
installed command still has the previous version's patch; running the new download's copy
installs the new patch and updates that command too. Accept the prompt to reinstall
`plasma-login-manager ...-1.99`.

### 3. Reinstall the lock screen

Only if you installed it before:

```sh
sudo sh lockscreen-noblur/install.sh
```

### 4. Install or update the sound format page

This is new, so run it if you want the page, or have it already:

```sh
sh sound-format/install.sh
```

### 5. Check your settings

Open **System Settings → Login Screen**. Options added since your last version start at
Plasma's normal behavior, so set them now ([the options](#2-login-screen)). If your login
wallpaper had gone back to Plasma's default, pick it again here once. Click **Apply** and reboot.

## After official Plasma updates

Official updates to Plasma Login Manager install normally, so you get security fixes right
away, and put the login screen back to stock. pacman prints a reminder; run this to get
your options back (here the installed command is the right one):

```sh
plasma-login-custom-rebuild
```

The lock screen reapplies itself automatically after Plasma updates. The sound format page
is its own package, so updates don't remove it. If it ever stops opening after a big KDE
update, run `sh sound-format/install.sh` again.

## Removing

- Login screen: see [`plasma-login-custom/README.md`](plasma-login-custom/README.md#remove)
- Lock screen: `sudo sh lockscreen-noblur/uninstall.sh` (see [`lockscreen-noblur/README.md`](lockscreen-noblur/README.md))
- Sound format page: `sh sound-format/uninstall.sh`

## Troubleshooting

- **"No such file or directory":** the terminal isn't in the downloaded folder. Go back to
  [step 1](#1-get-the-files-onto-cachyos)'s last paragraph and check `ls`.
- **The new options don't appear in System Settings after updating:** the rebuild used the
  old patch. Run `sh plasma-login-custom/plasma-login-custom-rebuild` from the new download
  folder, then close and reopen System Settings.
- **Login wallpaper went back to Plasma's default:** a Plasma Login Manager bug did that when
  you clicked Apply on the Login Screen page. This build fixes it. Pick your wallpaper again
  once in System Settings → Login Screen and click Apply, and it will stay.
- **Login screen build fails:** the official version stays installed and nothing changes.
  The usual cause is a KDE update that changed the code the patch edits.
- **No sound after changing the sound format:** set the device back to Automatic on the Sound
  Format page and click Apply. If the page doesn't open, run
  `rm ~/.config/wireplumber/wireplumber.conf.d/90-sound-format.conf` and log out and back in.
- **Lock screen wallpaper is black:** an earlier version of the lock screen patch did that.
  Run `sudo sh lockscreen-noblur/install.sh` from the new download.
- **Lock screen shows a plain blue "The session has been locked" screen:** the lock screen
  couldn't load. Run `sudo sh lockscreen-noblur/uninstall.sh` to go back to Plasma's own,
  and check `/usr/lib/kscreenlocker_greet --testing 2>&1 | grep -iE "qml|error"` for the reason.

## License

[GPL-2.0-or-later](LICENSE), except where a file says otherwise. The two clocks are based on
KDE's `Clock.qml` (LGPL-2.0-or-later) and the lock screen fader on KDE's `WallpaperFader.qml`
(GPL-2.0-or-later); both name their original authors. In `custom-options.patch`, changes to
KDE's files are under the same license as the file they change.
