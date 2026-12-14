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

The login screen is compiled on your computer, for your CPU. The script looks at the CPU
itself, so this works the same on CachyOS, Arch and other Arch-based systems. It picks the
first of these that your CPU can run:

| Build | CPUs |
|---|---|
| `znver4` | AMD Zen 4 and newer |
| `x86-64-v4` | Other CPUs with AVX-512 |
| `x86-64-v3` | CPUs with AVX2, which is most from 2015 on |
| `x86-64-v2` | CPUs with SSE4.2, which is most from 2009 on |
| `x86-64` | Any 64-bit Intel or AMD CPU |

It's also tuned for your exact CPU model. The Plasma Extras app shows your CPU and the build
it picks, or run `plasma-login-custom-rebuild detect`.

To pick one yourself, name it: `plasma-login-custom-rebuild x86-64-v3`. The script refuses
one your CPU can't run, since that build would crash the login screen at boot.
`pacman -Qi plasma-login-manager` shows the installed one in its description.

If you move this system to a computer with an older CPU, first run
`plasma-login-custom-rebuild x86-64`, which works on any of them.

The login screen spends almost all its time in Qt and the graphics driver, so don't expect
a visible speed difference.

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

From this folder, as your normal user (not with sudo):

```sh
sh uninstall.sh
```

## Source

`custom-options.patch` is the whole change, made against the Plasma Login Manager v6.8.4
release. Its code changes also apply to KDE's current development code (only the README
section needs redoing), so they could be submitted to KDE as merge requests.
