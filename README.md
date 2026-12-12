# Plasma login and lock screen tweaks for CachyOS

Two independent add-ons for KDE Plasma on CachyOS (or any Arch-based system):

| Folder | Changes | What it adds |
|---|---|---|
| [`plasma-login-custom`](plasma-login-custom) | The **login screen** at boot (Plasma Login Manager) | Settings for the clock (seconds, position, size), the password box (when it shows, how long, how low) and wallpaper blur, in System Settings, plus a fix for the login wallpaper resetting |
| [`lockscreen-noblur`](lockscreen-noblur) | The **lock screen** (Meta+L, after sleep) | No blur, top-left clock with seconds and year, click or key to show the password box |

You can install either one, or both.

## 1. Get the files onto CachyOS

This repository is private, so the download needs your GitHub sign-in. Use one of these:

**In a browser:** sign in to GitHub on the CachyOS machine, open this repository,
click **Code → Download ZIP**, and extract it in Dolphin (right-click → Extract → Extract
archive here). The extracted folder is named `plasma-login-custom-main`. Open it, then
press F4 (or right-click → Open Terminal Here) to get a terminal in it. Or type:

```sh
cd ~/Downloads/plasma-login-custom-main
```

**In a terminal:**

```sh
sudo pacman -S --needed github-cli
gh auth login
gh repo clone SugarButterBuns/plasma-login-custom
cd plasma-login-custom
```

Either way, your terminal is now in the downloaded folder. Run every command below from
there. `ls` should show `README.md`, `lockscreen-noblur` and `plasma-login-custom`.

## 2. Login screen settings

As your normal user (not with sudo):

```sh
sh plasma-login-custom/plasma-login-custom-rebuild
```

It asks for your password when needed and takes a few minutes. It builds Plasma Login Manager
from KDE's official source with Arch's official recipe plus a small patch, then installs it.
Accept the install prompt for `plasma-login-manager ...-1.99`.

Then open **System Settings → Login Screen**, set the clock, login prompt and wallpaper
options, click **Apply**, and reboot.

Check it installed: `pacman -Q plasma-login-manager` should end in `-1.99`.

The build is compiled for your CPU (x86-64, x86-64-v3, x86-64-v4 or znver4), matching your
CachyOS repositories. To choose one yourself, see
[CPU-optimized builds](plasma-login-custom/README.md#cpu-optimized-builds).

**After updates:** official updates to Plasma Login Manager install normally (so you get
security fixes right away) and put the login screen back to stock. pacman prints a reminder;
run this to get your options back:

```sh
plasma-login-custom-rebuild
```

More detail, including how to remove it: [`plasma-login-custom/README.md`](plasma-login-custom/README.md)

## 3. Lock screen

```sh
sudo sh lockscreen-noblur/install.sh
```

Press Meta+L to see it, or preview without locking:

```sh
/usr/lib/kscreenlocker_greet --testing
```

It reapplies itself automatically after Plasma updates. Settings (timer, clock, password box
position) are in `/etc/lockscreen-noblur.conf`; after editing, run `sudo lockscreen-noblur-apply`.

Remove it with `sudo sh lockscreen-noblur/uninstall.sh`. More detail: [`lockscreen-noblur/README.md`](lockscreen-noblur/README.md)

## Troubleshooting

- **"No such file or directory":** the terminal isn't in the downloaded folder. Go back to
  step 1's last paragraph and check `ls`.
- **Login wallpaper went back to Plasma's default:** a Plasma Login Manager bug did that when
  you clicked Apply on the Login Screen page. This build fixes it. Pick your wallpaper again
  once in System Settings → Login Screen and click Apply, and it will stay.
- **Login screen build fails:** the official version stays installed and nothing changes.
  The usual cause is a KDE update that changed the code the patch edits.
- **Lock screen shows a plain blue "The session has been locked" screen:** the lock screen
  couldn't load. Run `sudo sh lockscreen-noblur/uninstall.sh` to go back to Plasma's own,
  and check `/usr/lib/kscreenlocker_greet --testing 2>&1 | grep -iE "qml|error"` for the reason.
