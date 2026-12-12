# Plasma Login Manager with clock position and blur options

Adds two settings to Plasma Login Manager, the boot login screen:

- **Clock position:** center (as before), top left or top right
- **Blur wallpaper:** on (as before) or off, so the wallpaper stays sharp

They appear in **System Settings → Login Screen**, or can be set in `/etc/plasmalogin.conf`:

```ini
[Greeter]
ClockPosition=TopLeft
BlurWallpaper=false
```

The defaults match stock Plasma Login Manager, so nothing changes until you pick something.

## Install

On CachyOS, from this folder, as your normal user (not with sudo):

```sh
sh plasma-login-custom-rebuild
```

It asks for your password when it needs it. It builds Plasma Login Manager from
KDE's official source with Arch's official build recipe plus `custom-options.patch`,
then installs it. Set the options in System Settings, then reboot.

## Updates and security fixes

The package keeps its official name, so `pacman -Syu` installs official updates as
usual. When an update replaces this build, you get the fixes right away, the login
screen goes back to stock until you rebuild, and pacman prints a reminder:

```sh
plasma-login-custom-rebuild
```

If a future update changes the code so the patch no longer applies, the build stops
with an error and the official version stays installed.

## Remove

```sh
sudo pacman -S plasma-login-manager
sudo rm -rf /usr/local/share/plasma-login-custom /usr/local/bin/plasma-login-custom-rebuild /etc/pacman.d/hooks/zz-plasma-login-custom.hook
```

## Source

`custom-options.patch` is the whole change, made against the Plasma Login Manager v6.8.4
release. It also applies to KDE's current development code, so it could be submitted to KDE
as a merge request.
