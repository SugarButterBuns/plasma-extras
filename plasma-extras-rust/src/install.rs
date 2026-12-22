//! How each add-on is installed and removed.
//!
//! Anything that needs root goes through sudo, one plain command at a time, so what the app
//! may change can be read here. The first command that fails ends it.

use std::{fs, io::ErrorKind, path::Path};

use crate::{
    addon::AddOn,
    app::{APP, App, MENU_ENTRY, say},
    host::{Host, Result, Run, Stop, sudo},
    lockscreen, rebuild,
};

const LOCK_HOOK: &str = "/etc/pacman.d/hooks/zz-lockscreen-noblur.hook";
const LOGIN_HOOK: &str = "/etc/pacman.d/hooks/zz-plasma-login-custom.hook";

impl<H: Host> App<'_, H> {
    pub(crate) fn is_installed(&self, addon: AddOn) -> bool {
        match addon {
            AddOn::LoginScreen => self.host.exists(rebuild::COMMAND),
            AddOn::LockScreen => self.host.exists(lockscreen::COMMAND),
            AddOn::SoundFormat => {
                let query = Run::new("pacman", ["-Qq", "plasma-sound-format"]);
                !self.host.output(&query).is_empty()
            }
        }
    }

    pub(crate) fn install(&mut self, addon: AddOn, project: &Path) -> Result<()> {
        match addon {
            AddOn::LoginScreen => self.install_login_screen(&project.join("plasma-login-custom")),
            AddOn::LockScreen => self.install_lock_screen(&project.join("lockscreen-noblur")),
            AddOn::SoundFormat => self.install_sound_format(&project.join("sound-format")),
        }
    }

    pub(crate) fn remove(&mut self, addon: AddOn) -> Result<()> {
        match addon {
            AddOn::LoginScreen => self.remove_login_screen(),
            AddOn::LockScreen => self.remove_lock_screen(),
            AddOn::SoundFormat => self.remove_sound_format(),
        }
    }

    /// Runs a program that has to work before anything else is done
    pub(crate) fn step(&mut self, run: &Run) -> Result<()> {
        if self.host.run(run)? {
            Ok(())
        } else {
            Err(Stop::ProgramFailed)
        }
    }

    fn copy_file(&mut self, from: &Path, to: &str) -> Result<()> {
        self.step(&sudo(["install", "-Dm644"]).arg(from).arg(to))
    }

    /// Copies this app to `path`, where it does the job of the command with that name
    fn copy_app(&mut self, path: &str) -> Result<()> {
        // Through a pipe, because root can't read every user's files
        let mut copy = sudo(["install", "-Dm755", "/dev/stdin", path]);
        copy.input = Some(self.host.this_app()?);
        self.step(&copy)
    }

    fn install_login_screen(&mut self, from: &Path) -> Result<()> {
        // What the rebuild command needs, so it also works without this app
        self.copy_file(&from.join("custom-options.patch"), rebuild::PATCH)?;
        self.copy_app(rebuild::COMMAND)?;
        self.copy_file(&from.join("zz-plasma-login-custom.hook"), LOGIN_HOOK)?;
        self.rebuild("auto")?;
        Ok(())
    }

    fn remove_login_screen(&mut self) -> Result<()> {
        // First, or it would print its reminder to rebuild
        self.step(&sudo(["rm", "-f", LOGIN_HOOK]))?;
        // After an official update it's already the official one
        if self.host.exists(rebuild::ACTIVE) {
            self.step(&sudo(["pacman", "-S", "plasma-login-manager"]))?;
        }
        // Earlier versions of the build also installed a debug package
        let debug = "plasma-login-manager-debug";
        let version = self.host.output(&Run::new("pacman", ["-Q", debug]));
        if version.trim_end().ends_with(".99") {
            self.step(&sudo(["pacman", "-R", debug]))?;
        }
        self.step(&sudo(["rm", "-rf", rebuild::FOLDER, rebuild::COMMAND]))?;
        say!(
            self,
            "Official login screen restored. You'll see it after you restart."
        );
        Ok(())
    }

    fn install_lock_screen(&mut self, from: &Path) -> Result<()> {
        let (folder, plasma) = (lockscreen::FOLDER, lockscreen::PLASMA);
        for file in ["NoBlurFader.qml", "CustomClock.qml"] {
            self.copy_file(&from.join(file), &format!("{folder}/{file}"))?;
        }
        // Settings that are already there are the user's
        if !self.host.exists(lockscreen::CONF) {
            self.copy_file(&from.join("lockscreen-noblur.conf"), lockscreen::CONF)?;
        }
        // The first version of this add-on edited Plasma's files in place. Plasma's originals
        // have to come back before this one can start clean.
        let old = ["NoBlurFader", "SecondsClock", "CustomClock"]
            .map(|name| format!("{plasma}/{name}.qml"));
        if self.host.exists(&old[0]) {
            self.step(&sudo(["rm", "-f"]).args(old))?;
            self.step(&reinstall_plasma())?;
        } else if self.lock_screen_patched() && !self.host.exists(lockscreen::ORIGINAL) {
            self.step(&reinstall_plasma())?;
        }
        // The hook runs the command, so the command goes first
        self.copy_app(lockscreen::COMMAND)?;
        self.copy_file(&from.join("zz-lockscreen-noblur.hook"), LOCK_HOOK)?;
        self.step(&sudo([lockscreen::COMMAND]))
    }

    fn remove_lock_screen(&mut self) -> Result<()> {
        // After a Plasma update that wasn't patched, it's already Plasma's own
        if self.lock_screen_patched() {
            if self.host.exists(lockscreen::ORIGINAL) {
                self.step(&sudo(["cp", lockscreen::ORIGINAL, lockscreen::SCREEN]))?;
            } else {
                // First the hook, or it would patch the new one
                self.step(&sudo(["rm", "-f", LOCK_HOOK]))?;
                self.step(&reinstall_plasma())?;
            }
        }
        let files = [
            lockscreen::FOLDER,
            lockscreen::COMMAND,
            LOCK_HOOK,
            lockscreen::CONF,
        ];
        self.step(&sudo(["rm", "-rf"]).args(files))?;
        say!(self, "Original lock screen restored.");
        Ok(())
    }

    fn lock_screen_patched(&self) -> bool {
        let screen = self.host.file(lockscreen::SCREEN).unwrap_or_default();
        screen.contains(lockscreen::MARK)
    }

    fn install_sound_format(&mut self, from: &Path) -> Result<()> {
        self.step(&sudo(["pacman", "-S", "--needed", "base-devel"]))?;
        // Leaves no build files behind, whatever happens
        let temp = self.host.temp_folder()?;
        let folder = temp.path().as_os_str();
        let mut build = Run::new("makepkg", ["-sif"]);
        build.dir = Some(from.to_owned());
        build.env = vec![("BUILDDIR", folder.into()), ("PKGDEST", folder.into())];
        self.step(&build)
    }

    fn remove_sound_format(&mut self) -> Result<()> {
        self.step(&sudo(["pacman", "-R", "plasma-sound-format"]))?;
        let config = self.host.user_folder("XDG_CONFIG_HOME", ".config");
        for file in [
            "soundformatrc",
            "wireplumber/wireplumber.conf.d/90-sound-format.conf",
        ] {
            let path = config.join(file);
            match fs::remove_file(&path) {
                // Not there unless a format was picked
                Err(error) if error.kind() != ErrorKind::NotFound => {
                    return Err(Stop::at(&path)(error));
                }
                _ => {}
            }
        }
        let restart = Run::new("systemctl", ["--user", "restart", "wireplumber.service"]);
        if self.host.run(&restart)? {
            say!(self, "Your sound devices use automatic formats again.");
        } else {
            say!(
                self,
                "Restart the computer to put your sound devices back to automatic formats."
            );
        }
        Ok(())
    }

    /// Adds this app to the application menu and as a command, so it's easy to find again.
    /// This is also how an installed copy gets updated, since only root can change it.
    pub(crate) fn install_app(&mut self) -> Result<()> {
        self.copy_app(APP)?;
        let mut entry = sudo(["install", "-Dm644", "/dev/stdin", MENU_ENTRY]);
        entry.input = Some(menu_entry().into_bytes());
        self.step(&entry)
    }
}

/// Brings back all of Plasma's own lock screen files
fn reinstall_plasma() -> Run {
    sudo(["pacman", "-S", "plasma-desktop"])
}

fn menu_entry() -> String {
    format!(
        "\
[Desktop Entry]
Type=Application
Name=Plasma Extras
Comment=Install, update or remove the Plasma Extras add-ons
Exec={APP}
Icon=preferences-desktop-plasma
Terminal=true
Categories=System;
"
    )
}
