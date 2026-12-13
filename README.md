# Plasma Extras

Login screen, lock screen and sound settings that KDE Plasma doesn't have, for CachyOS
(or any Arch-based system). There are three add-ons. Pick any of them; none needs the others.

| Add-on | What you get |
|---|---|
| [**Login screen**](plasma-login-custom) | More settings for the screen where you log in after starting the computer: clock with seconds, clock position and size, when the password box shows, and wallpaper blur. Also fixes the login wallpaper resetting. |
| [**Lock screen**](lockscreen-noblur) | When you lock with Meta+L (Meta is the Windows key): no blur, a clock with seconds in the top left, and the password box only shows when you click or press a key. |
| [**Sound Format**](sound-format) | A settings page to choose the bit depth and sample rate (Hz) of your headphones, speakers and microphone, like Windows has, with a test sound and a live monitor. |

This is an unofficial project, not made or supported by KDE, Arch or CachyOS. Please don't
report problems with it to them. It's made for Plasma 6.8 and tested on one CachyOS machine.
It changes system files, so read the scripts first if you want to know exactly what they do.
You can [remove everything](#remove) again.

## Install

You don't need to know Linux well for this. It's one small app with a menu.

**1. Open a terminal.** Press the Meta (Windows) key, type `Konsole`, and press Enter. Copy
a command below, paste it there with **Ctrl+Shift+V**, and press Enter to run it.

**2. Update your system**, then restart the computer and open the terminal again:

```sh
sudo pacman -Syu
```

It asks for your password. Nothing shows while you type it; that's normal. Press Enter when
it asks to proceed.

**3. Download the app and start it:**

```sh
curl -fL --create-dirs -o ~/Downloads/plasma-extras https://github.com/SugarButterBuns/plasma-extras/releases/latest/download/plasma-extras && bash ~/Downloads/plasma-extras
```

You'll see this menu:

```
Plasma Extras - login screen, lock screen and sound add-ons for KDE Plasma

  Login screen  not installed
  Lock screen   not installed
  Sound Format  not installed

What would you like to do? (arrow keys, then Enter)
> Install add-ons
  Help
  Quit
```

**4. Choose Install add-ons.** Tick the ones you want with the Space key, then press Enter. The
login screen takes a few minutes; the others are quick. At the end it tells you what
worked and what to do next.

After that, **Plasma Extras** is in your application menu, so you won't need these commands
again. You can delete the downloaded file.

## Use

- **Lock screen:** press Meta+L. To change how it looks, see [its settings](lockscreen-noblur/README.md#settings).
- **Sound Format:** open **System Settings → Sound Format**, pick a format and click **Apply**.
  [More about it](sound-format/README.md)
- **Login screen:** open **System Settings → Login Screen**, choose from the options below,
  click **Apply**, and restart. Until you change something, it looks like it always did.

| Option | What it does |
|---|---|
| **Show seconds** | Adds seconds to the clock |
| **Clock position** | Center, top left or top right |
| **Clock size** | 50% to 200% of the normal size |
| **Show when the mouse moves** | Untick it so only a click or a key press shows the password box |
| **Hide after** | Seconds before the password box hides (Plasma's normal is 10) |
| **Lower by** | Moves the password box down, up to 20% of the screen height |
| **Blur when the login prompt is shown** | Untick it to keep the wallpaper sharp |

## Update

Open **Plasma Extras** from the application menu and choose **Update or repair what I have**.
It always gets the newest version, and your settings are kept.

**Did you install this before the app existed?** Do step 3 of [Install](#install) once. It finds
the add-ons you have. Then choose **Update or repair what I have**, and delete your old download folder.

### After a KDE update

Only the login screen needs you. An official update to it puts the normal login screen back.
To get your options back, open **Plasma Extras** and choose **Update or repair what I have**.

The lock screen puts itself back. The sound page isn't affected; if it ever stops opening
after a big update, do the same.

## Remove

Open **Plasma Extras**, choose **Remove add-ons**, and tick the ones to remove. KDE's own
version comes back. When none are left, the app removes itself too.

## If something goes wrong

- **"Couldn't download Plasma Extras":** check your internet connection and try again.
- **It says this computer doesn't use Plasma Login Manager:** you have a different login
  screen (often SDDM), so that add-on can't change it. The other two still work.
- **An add-on failed to install:** update your system (step 2), restart, and try again. If
  the login screen still fails, KDE has probably changed the code this project edits. Your
  normal login screen stays in place.
- **Login wallpaper went back to Plasma's default:** pick it again once in **System Settings →
  Login Screen** and click **Apply**. The login screen add-on fixes the bug that caused it.
- **No sound after changing the sound format:** set the device back to **Automatic** on the
  Sound Format page and click **Apply**. If the page doesn't open, run this, then log out and back in:

  ```sh
  rm ~/.config/wireplumber/wireplumber.conf.d/90-sound-format.conf
  ```

- **Lock screen wallpaper is black:** an early version did that. Choose **Update or repair what I have**.
- **Lock screen is plain blue and says "The session has been locked":** you can still unlock.
  Then open **Plasma Extras** and remove the lock screen add-on.

## For experienced users

[`plasma-extras`](plasma-extras) is a readable script, not a compiled program. It downloads
this repository to a temporary folder and runs the add-on's own installer from it. It also
takes commands, such as `plasma-extras install lock-screen`; see `plasma-extras help`.

You can also clone this repository and run `bash plasma-extras` in it, which uses the files
in the clone, or install one add-on from its own folder; see the README there.

The login screen add-on builds Plasma Login Manager 6.8.4 from KDE's source with Arch's own
recipe plus a patch, compiled [for your CPU](plasma-login-custom/README.md#cpu-optimized-builds).

## License

[GPL-2.0-or-later](LICENSE), except where a file says otherwise. The two clocks are based on
KDE's `Clock.qml` (LGPL-2.0-or-later) and the lock screen fader on KDE's `WallpaperFader.qml`
(GPL-2.0-or-later); both name their original authors. In `custom-options.patch`, changes to
KDE's files are under the same license as the file they change.
