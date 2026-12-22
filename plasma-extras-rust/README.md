# Plasma Extras app in Rust (preview)

A port of [`../plasma-extras`](../plasma-extras), the Bash app that is published and that
the main README describes. Commands, menus, messages and exit codes are the same. This one
is released as a preview. The main README's download is still the Bash app.

Build it on Linux:

```sh
cargo build --release
```

`target/release/plasma-extras` downloads the newest add-ons and installs them itself. It uses the
add-ons beside it instead if you copy it into the main folder.

What differs:

- It updates itself, described below. The Bash app runs the newest copy from GitHub instead.
- After an install it puts itself in the application menu, in place of the Bash app.
  Installing or updating anything with the Bash app puts that one back.
- It doesn't run the add-ons' shell scripts, but does their work itself, described below.
- Lists don't repeat themselves in a narrow window, and Ctrl+Z is off in the menu, where it
  would leave the keys dead.
- Naming an add-on twice installs it once.
- `update` and `remove` refuse before downloading anything, not after, and `remove` never
  downloads at all.
- Each build gets its own folder, which is deleted however it ends.

The code: `app.rs` has the commands, `install.rs` what installing and removing does, `menu.rs`
the menu and `picker.rs` its lists. They reach the computer only through the `Host` trait in
`host.rs`. `system.rs`, `signals.rs` and `terminal.rs` are the real one, and only build on Linux.

`cargo test` runs all of the app, menu included, against a made-up computer, so it works on
Windows too, except for those three files. There it needs the MSVC toolchain:
`cargo +stable-x86_64-pc-windows-msvc test`.

## The shell scripts it replaces

| Script | Now in |
|---|---|
| `install.sh` and `uninstall.sh` of each add-on | `install.rs` |
| `plasma-login-custom-rebuild` | `rebuild.rs`, and `cpu.rs` for picking the build |
| `lockscreen-noblur-apply` | `lockscreen.rs` |

The last two are also commands in `/usr/local/bin`, for a rebuild after a KDE update and for the
pacman hook. There they're copies of this app, which looks at the name it was started with.

Both apps leave the same files behind, so either can update or remove what the other installed.
The Bash app still needs the scripts. Until it's retired, a change to one needs the same change
here, and a release. Still used from the add-ons' folders: the patch, the pacman hooks, the QML
files, the default settings, and Sound Format's source with its `PKGBUILD`.

## How it updates itself

The app always downloads the newest add-ons. With them comes `newest-release`, one line with
the newest version of this app and its SHA-256 checksum. If that version is newer, the app
downloads it from the GitHub release, checks the checksum, makes sure it starts, and lets it
take over. If any of that fails, it says so and carries on as it is.

A copy you downloaded replaces its own file. The one in the application menu belongs to root,
so it's replaced the next time you install or update an add-on, which asks for your password
anyway. Until then it fetches the new version each time you open it.

To release a new version:

1. Raise `version` in `Cargo.toml`, run `cargo build --release` on Linux, and commit.
2. Publish a GitHub release tagged `v` and the version, such as `v2.0.0`, with
   `target/release/plasma-extras` attached. Mark it as a pre-release: the main README's command
   starts the latest release with `bash`, which can't run this app.
3. Only then write that version and the file's checksum to `newest-release`, and push it:

   ```sh
   echo "2.0.0 $(sha256sum target/release/plasma-extras | cut -d' ' -f1)" > newest-release
   ```
