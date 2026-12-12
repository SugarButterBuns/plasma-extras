# Plasma Login Manager with more login screen options

Adds these settings to Plasma Login Manager, the boot login screen:

- **Clock:** show seconds, position (center as before, top left or top right), and size
  (50-200%). In the corners the clock is smaller and lines up with the edge, like the
  lock screen patch, with the seconds and AM/PM the same size as the time.
- **Login prompt** (the password box): show it only on a click or key press instead of
  when the mouse moves, how many seconds before it hides (Plasma uses 10), and how far to
  lower it (0-20% of the screen height)
- **Blur wallpaper:** on (as before) or off, so the wallpaper stays sharp

It also fixes a Plasma Login Manager bug: clicking **Apply** on the Login Screen page reset
the login wallpaper to Plasma's default, unless you picked the wallpaper again first.

They appear in **System Settings → Login Screen**, or can be set in `/etc/plasmalogin.conf`:

```ini
[Greeter]
ClockPosition=TopLeft
ShowSeconds=true
ClockScale=100
BlurWallpaper=false
ShowPromptOnMouseMove=false
PromptTimeout=5
PromptOffset=15
```

At high **Lower by** values on small screens, the Sleep/Restart/Shut Down buttons under the
password box get close to the bottom edge; lower it less if they do.

The defaults match stock Plasma Login Manager, so nothing changes until you pick something.

## Install

On CachyOS, from this folder, as your normal user (not with sudo):

```sh
sh plasma-login-custom-rebuild
```

It asks for your password when it needs it. It builds Plasma Login Manager from
KDE's official source with Arch's official build recipe plus `custom-options.patch`,
then installs it. Set the options in System Settings, then reboot.

## CPU-optimized builds

Like CachyOS's own packages, the build is compiled for your CPU. By default it picks the
same target as your CachyOS repositories:

| Target | CachyOS repository | CPUs |
|---|---|---|
| `x86-64` | `cachyos` | Any 64-bit x86 CPU |
| `x86-64-v3` | `cachyos-v3` | Most CPUs from 2015 on (AVX2) |
| `x86-64-v4` | `cachyos-v4` | CPUs with AVX-512 |
| `znver4` | `cachyos-znver4` | AMD Zen 4 and Zen 5 |

To pick one yourself, name it: `plasma-login-custom-rebuild x86-64-v3`. The script refuses
a target your CPU can't run, since that build would crash the login screen at boot.
`pacman -Qi plasma-login-manager` shows the target in its description.

The login screen spends almost all its time in Qt and the graphics driver, which CachyOS
already optimizes, so don't expect a visible speed difference.

## Updates and security fixes

The package keeps its official name, so `pacman -Syu` installs official updates as
usual. When an update replaces this build, you get the fixes right away, the login
screen goes back to stock until you rebuild, and pacman prints a reminder:

```sh
plasma-login-custom-rebuild
```

If a future update changes the code so the patch no longer applies, the build stops
with an error and the official version stays installed.

## Updating this project

To install a newer version of this project, run the script from the new download
(`sh plasma-login-custom-rebuild` in this folder), not the installed
`plasma-login-custom-rebuild`: the installed one builds with the patch it was installed
with. Running the new copy installs the new patch and updates the installed command.

## Remove

```sh
sudo pacman -S plasma-login-manager
sudo rm -rf /usr/local/share/plasma-login-custom /usr/local/bin/plasma-login-custom-rebuild /etc/pacman.d/hooks/zz-plasma-login-custom.hook
```

## Source

`custom-options.patch` is the whole change, made against the Plasma Login Manager v6.8.4
release. Its code changes also apply to KDE's current development code (only the README
section needs redoing), so they could be submitted to KDE as merge requests.
