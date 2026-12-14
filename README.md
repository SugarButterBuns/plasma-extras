# Plasma Extras

**Extra settings for KDE Plasma's login screen, lock screen and sound.** Made for CachyOS,
and works on other Arch-based systems. It's free, has no ads or tracking, and can be fully removed.

There are three add-ons. Pick the ones you want; none needs the others.

| Add-on | Normal KDE Plasma | With the add-on |
|---|---|---|
| **Login screen**<br>after you start the computer | Clock without seconds, always in the center. Wallpaper always blurs. | Choose the clock's position and size, show seconds, turn off the blur, and decide when the password box shows. |
| **Lock screen**<br>when you press Meta+L | Wallpaper blurs and the password box pops up when the mouse moves. | Wallpaper stays sharp, with a clock with seconds in the top left. The password box shows when you click or press a key, like Windows 11. |
| **Sound Format**<br>in System Settings | No setting for bit depth or sample rate (Hz). | Pick them for each headset, speaker and microphone, like on Windows. Includes a test sound and a live monitor. |

![The Sound Format page in System Settings, with a format list for each device and a live monitor below](images/sound-format.png)

*The Sound Format page. The Live Monitor shows what each device is really using.*

**On this page:** [Install](#install) · [Use](#use) · [Update](#update) · [Remove](#remove) ·
[Is it safe?](#is-it-safe) · [Privacy](#privacy) · [If something goes wrong](#if-something-goes-wrong)

## Install

You don't need to know Linux well for this. It's one small app with a menu. It works on
CachyOS and other Arch-based systems with KDE Plasma 6.8.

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

  Your CPU      AMD Ryzen 7 7800X3D 8-Core Processor
  Best build    znver4 (AMD Zen 4 and newer), picked automatically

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

- **Login screen:** open **System Settings → Login Screen**, choose your options, click
  **Apply**, and restart. Until you change something, it looks like it always did.
- **Lock screen:** press Meta+L (Meta is the Windows key). To change how it looks, see
  [its settings](lockscreen-noblur/README.md#settings).
- **Sound Format:** open **System Settings → Sound Format**, pick a format and click
  **Apply**. Sound stops for a moment while it changes. [More about it](sound-format/README.md)

<details>
<summary>All login screen options</summary>

| Option | What it does |
|---|---|
| **Show seconds** | Adds seconds to the clock |
| **Clock position** | Center, top left or top right |
| **Clock size** | 50% to 200% of the normal size |
| **Show when the mouse moves** | Untick it so only a click or a key press shows the password box |
| **Hide after** | Seconds before the password box hides (Plasma's normal is 10) |
| **Lower by** | Moves the password box down, up to 20% of the screen height |
| **Blur when the login prompt is shown** | Untick it to keep the wallpaper sharp |

</details>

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

## Is it safe?

You're letting this change your login and lock screens, so it's fair to ask. Here is what it
does, including the downsides.

**Your password**

- The add-ons don't read, save or send your password. They change how the login and lock
  screens look and when the password box shows. The parts of KDE that check your password
  aren't changed.
- The app itself never sees it either. When it needs permission to change system files, the
  password question comes from `sudo`, Linux's own tool for that.

**What it changes**

| Part | What it adds or changes |
|---|---|
| Login screen | Replaces the Plasma Login Manager package with one built on your computer from KDE's official source plus [this patch](plasma-login-custom/custom-options.patch). The source's KDE signature is checked first. Also adds a command that rebuilds it, `plasma-login-custom-rebuild`. |
| Lock screen | Edits one Plasma file, `LockScreenUi.qml`, and keeps the original to put back. |
| Sound Format | Adds one package. Your choices are saved in your own `~/.config` folder. |
| The app | Adds the `plasma-extras` command and its application menu entry. |

The login and lock screen add-ons also each add a small pacman hook. After a KDE update, one
prints a reminder and the other puts the lock screen changes back.

**What you should know before installing**

- **You're trusting this GitHub account.** The app always downloads and runs the newest code
  from this repository, some of it with administrator rights. The download is encrypted
  (HTTPS) but not separately signed. To check the code first, see
  [For experienced users](#for-experienced-users).
- **It's unofficial.** It isn't made, checked or supported by KDE, Arch or CachyOS, so please
  don't report problems with it to them. Nobody independent has done a security review.
- **It's tested on one CachyOS computer**, plus a test system.

**Updates and breakage**

- You still get official security updates. A newer official login screen replaces this one
  as usual, and your extra options turn off until you choose **Update or repair what I have**.
- If the changed lock screen can't load, Plasma shows its own basic one, where you can still unlock.
- If the login screen ever doesn't appear, press **Ctrl+Alt+F3**, log in with your username
  and password, and put the official one back with `sudo pacman -S plasma-login-manager`. Then
  restart with `reboot`.

## Privacy

- **Nothing is collected.** There's no account, tracking, statistics or crash reporting.
- **The add-ons don't go online.** Only the app does, when you open it or use it to install something.
- **Sound Format never records or listens.** It reads the names of your sound devices and the formats
  they support, and the test only plays a beep. This stays on your computer.

The app downloads only from these places. Like any website, they can see your IP address:

| Where | What for |
|---|---|
| github.com | The app and the add-ons, each time you open the app |
| Your normal CachyOS or Arch package servers | Tools needed to build the add-ons |
| gitlab.archlinux.org | Arch's build recipe, for the login screen |
| download.kde.org (or one of its mirrors) | KDE's source code, for the login screen |

GitHub shows how many times the app was downloaded, but not who downloaded it.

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

**To read the code before running it,** clone this repository, look through it, and run
`bash plasma-extras` in the clone. That uses the files in the clone instead of downloading
the newest ones. The installed app always uses the newest ones. You can also install one add-on from its own folder; see the README there.

The login screen add-on builds Plasma Login Manager 6.8.4 from KDE's source with Arch's own
recipe plus a patch, compiled for the best build [your CPU can run](plasma-login-custom/README.md#cpu-optimized-builds).

## License

[GPL-2.0-or-later](LICENSE), except where a file says otherwise. The two clocks are based on
KDE's `Clock.qml` (LGPL-2.0-or-later) and the lock screen fader on KDE's `WallpaperFader.qml`
(GPL-2.0-or-later); both name their original authors. In `custom-options.patch`, changes to
KDE's files are under the same license as the file they change.
