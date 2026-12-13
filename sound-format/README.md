# Sound Format page for System Settings

Choose the bit depth and sample rate (Hz) of each sound device, like in Windows' sound
settings. KDE Plasma has no setting for this.

It adds a **Sound Format** page to System Settings, under Input & Output. For each device,
pick a format such as "24 bit, 96000 Hz", or leave it on **Automatic**.

**Test** plays a soft beep on an output every second until you press Stop. The **Live
Monitor** at the bottom shows what each device is really doing, twice a second: bit depth,
Hz, channels, and the sound driver's own name for the format. Press Test, pick another
format and click Apply to watch it change.

## Install

On CachyOS or Arch, from this folder, as your normal user (not with sudo):

```sh
sh install.sh
```

It builds a normal package, `plasma-sound-format`, and installs it. Run it again from a
newer download to update it. It's separate from KDE's own packages, so KDE updates don't
remove it.

## Good to know

- **Sound stops for a moment** when you apply a change, because the sound devices are
  reopened. Bluetooth sound may need a reconnect.
- **If a device doesn't accept a format**, the page switches it back by itself after about
  10 seconds and tells you. Keep System Settings open until then.
- **Automatic** is Plasma's normal behavior: PipeWire, the Linux sound system, uses the
  highest bit depth the device has and usually 48000 Hz.
- **A higher rate doesn't improve 44100 or 48000 Hz music or videos.** It matters for sound
  that was recorded at a higher rate. It also uses a little more CPU.
- **Bluetooth devices aren't listed.** They choose their own format.
- Settings are kept for devices that aren't connected, and are only for your user.

## How it works

The page asks PipeWire (`pw-dump`) for the devices and their formats. For USB devices it
reads the exact list from `/proc/asound`. Your choices are written as WirePlumber rules to
`~/.config/wireplumber/wireplumber.conf.d/90-sound-format.conf`, then WirePlumber is
restarted. The Live Monitor reads the sound driver's `/proc/asound/card*/pcm*/sub0` files,
so it shows the hardware's format rather than PipeWire's settings. For outputs, the rule also makes PipeWire itself run at the chosen rate while
the device is in use, so nothing is converted to 48000 Hz on the way. No system files are
changed, and other WirePlumber rules you have are kept.

## Remove

```sh
sh uninstall.sh
```

This also puts every device back to Automatic.
