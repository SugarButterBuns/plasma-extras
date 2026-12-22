//! The add-ons, and what can be said about them without touching the system.

use std::path::{Path, PathBuf};

use crate::style::Style;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddOn {
    LoginScreen,
    LockScreen,
    SoundFormat,
}

impl AddOn {
    pub const ALL: [Self; 3] = [Self::LoginScreen, Self::LockScreen, Self::SoundFormat];

    /// The name used in commands
    pub fn id(self) -> &'static str {
        match self {
            Self::LoginScreen => "login-screen",
            Self::LockScreen => "lock-screen",
            Self::SoundFormat => "sound-format",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|addon| addon.id() == id)
    }

    /// Every id, for messages: "login-screen lock-screen sound-format"
    pub fn all_ids() -> String {
        Self::ALL.map(Self::id).join(" ")
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::LoginScreen => "Login screen",
            Self::LockScreen => "Lock screen",
            Self::SoundFormat => "Sound Format",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Self::LoginScreen => "more settings for the screen after startup",
            Self::LockScreen => "no blur, clock with seconds, for Meta+L",
            Self::SoundFormat => "pick the bit depth and Hz of your sound",
        }
    }

    pub fn next_step(self) -> &'static str {
        match self {
            Self::LoginScreen => {
                "choose your options in System Settings > Login Screen, then restart."
            }
            Self::LockScreen => "press Meta+L to see it. Meta is the Windows key.",
            Self::SoundFormat => {
                "open System Settings > Sound Format. Reopen System Settings if it's open."
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Task {
    Install,
    Remove,
}

/// The facts that decide which add-ons work on this computer
#[derive(Clone, Debug)]
pub struct Machine {
    /// As `uname -m` prints it
    pub arch: String,
    /// Where display-manager.service points, if it's a link
    pub display_manager: Option<PathBuf>,
    pub has_lock_screen: bool,
}

impl Machine {
    pub fn is_x86_64(&self) -> bool {
        self.arch == "x86_64"
    }

    /// Why an add-on can't work on this computer, or `None` if it can
    pub fn blocked(&self, addon: AddOn) -> Option<&'static str> {
        if addon != AddOn::LockScreen && !self.is_x86_64() {
            return Some("it needs a 64-bit Intel or AMD CPU");
        }
        match addon {
            AddOn::LoginScreen if !self.uses_plasma_login() => {
                Some("this computer doesn't use Plasma Login Manager")
            }
            AddOn::LockScreen if !self.has_lock_screen => {
                Some("KDE Plasma's lock screen wasn't found")
            }
            _ => None,
        }
    }

    fn uses_plasma_login(&self) -> bool {
        self.display_manager
            .as_deref()
            .and_then(Path::to_str)
            .is_some_and(|target| target.ends_with("/plasmalogin.service"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    NotInstalled,
    Blocked(&'static str),
    /// Set up, but the login screen in use is KDE's own
    NotActive,
    Installed,
}

impl Status {
    pub fn is_installed(self) -> bool {
        matches!(self, Self::Installed | Self::NotActive)
    }

    pub fn text(self, style: &Style) -> String {
        let (color, text) = match self {
            Self::NotInstalled => (style.dim, "not installed"),
            Self::Blocked(why) => (style.dim, why),
            Self::NotActive => (
                style.red,
                "not active; choose Update or repair to turn it on",
            ),
            Self::Installed => (style.green, "installed"),
        };
        format!("{color}{text}{}", style.off)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn machine(arch: &str, display_manager: Option<&str>, has_lock_screen: bool) -> Machine {
        Machine {
            arch: arch.into(),
            display_manager: display_manager.map(PathBuf::from),
            has_lock_screen,
        }
    }

    #[test]
    fn ids_round_trip() {
        for addon in AddOn::ALL {
            assert_eq!(AddOn::from_id(addon.id()), Some(addon));
        }
        assert_eq!(AddOn::from_id("Login-Screen"), None);
        assert_eq!(AddOn::from_id(""), None);
        assert_eq!(AddOn::all_ids(), "login-screen lock-screen sound-format");
    }

    #[test]
    fn nothing_is_blocked_on_a_plasma_login_computer() {
        let pc = machine(
            "x86_64",
            Some("/usr/lib/systemd/system/plasmalogin.service"),
            true,
        );
        assert!(AddOn::ALL.iter().all(|addon| pc.blocked(*addon).is_none()));
    }

    #[test]
    fn other_login_screens_block_only_the_login_add_on() {
        for target in [
            Some("/usr/lib/systemd/system/sddm.service"),
            // The whole file name has to match, not just its end
            Some("/usr/lib/systemd/system/notplasmalogin.service"),
            Some("plasmalogin.service"),
            None,
        ] {
            let pc = machine("x86_64", target, true);
            assert_eq!(
                pc.blocked(AddOn::LoginScreen),
                Some("this computer doesn't use Plasma Login Manager")
            );
            assert_eq!(pc.blocked(AddOn::LockScreen), None);
            assert_eq!(pc.blocked(AddOn::SoundFormat), None);
        }
    }

    #[test]
    fn arm_blocks_what_has_to_be_built() {
        let pc = machine("aarch64", Some("/x/plasmalogin.service"), true);
        let why = Some("it needs a 64-bit Intel or AMD CPU");
        assert_eq!(pc.blocked(AddOn::LoginScreen), why);
        assert_eq!(pc.blocked(AddOn::SoundFormat), why);
        assert_eq!(pc.blocked(AddOn::LockScreen), None);
    }

    #[test]
    fn missing_lock_screen_blocks_it() {
        let pc = machine("x86_64", None, false);
        assert_eq!(
            pc.blocked(AddOn::LockScreen),
            Some("KDE Plasma's lock screen wasn't found")
        );
    }
}
