//! Changes Plasma's lock screen using the settings in /etc/lockscreen-noblur.conf.
//!
//! This is `lockscreen-noblur-apply`. A pacman hook runs it as root whenever a Plasma update
//! replaces the lock screen, so it's safe to rerun, and a lock screen it doesn't recognize is
//! left as Plasma made it.

use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

use tempfile::NamedTempFile;

pub const COMMAND: &str = "/usr/local/bin/lockscreen-noblur-apply";

/// The folder with Plasma's lock screen
pub(crate) const PLASMA: &str =
    "/usr/share/plasma/shells/org.kde.plasma.desktop/contents/lockscreen";
/// The add-on's own files, and Plasma's original
pub(crate) const FOLDER: &str = "/usr/local/share/lockscreen-noblur";
pub(crate) const SCREEN: &str =
    "/usr/share/plasma/shells/org.kde.plasma.desktop/contents/lockscreen/LockScreenUi.qml";
pub(crate) const ORIGINAL: &str = "/usr/local/share/lockscreen-noblur/LockScreenUi.qml.orig";
pub(crate) const CONF: &str = "/etc/lockscreen-noblur.conf";

pub(crate) const MARK: &str = "// patched by lockscreen-noblur";
const IMPORT: &str = "import org.kde.breeze.components";
/// Each change needs one of these. Without it, only that change is skipped.
const PARTS: [&str; 5] = [
    "WallpaperFader {",
    "id: fadeoutTimer",
    "uiVisible = seenPositionChange;",
    "id: mainStack",
    "Clock {",
];

#[derive(Debug, PartialEq, Eq)]
struct Settings {
    hide_seconds: u32,
    show_on_mouse_move: bool,
    /// Percent of the screen height
    password_box_lower: u32,
    clock_top_left: bool,
    show_seconds: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hide_seconds: 5,
            show_on_mouse_move: false,
            password_box_lower: 20,
            clock_top_left: true,
            show_seconds: true,
        }
    }
}

impl Settings {
    /// Reads `NAME=value` lines. The shell version ran this file as a script, so quotes and
    /// comments after a value work here too. Bad numbers become the default.
    fn parse(text: &str) -> Self {
        let mut settings = Self::default();
        for (name, value) in text.lines().filter_map(|line| line.split_once('=')) {
            let value = value_of(value);
            match name.trim() {
                "HIDE_SECONDS" => {
                    settings.hide_seconds = match number(value) {
                        None | Some(0) => 5,
                        Some(seconds) => seconds.min(600),
                    }
                }
                "SHOW_ON_MOUSE_MOVE" => settings.show_on_mouse_move = value == "yes",
                "PASSWORD_BOX_LOWER" => {
                    settings.password_box_lower = number(value).unwrap_or(20).min(30);
                }
                "CLOCK_POSITION" => settings.clock_top_left = value != "center",
                "SHOW_SECONDS" => settings.show_seconds = value == "yes",
                _ => {}
            }
        }
        settings
    }
}

fn value_of(text: &str) -> &str {
    let text = text.trim();
    for quote in ['"', '\''] {
        if let Some((value, _)) = text
            .strip_prefix(quote)
            .and_then(|rest| rest.split_once(quote))
        {
            return value;
        }
    }
    text.split_whitespace().next().unwrap_or_default()
}

fn number(text: &str) -> Option<u32> {
    let digits = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    // Too many digits to fit is still a number, just a large one
    digits.then(|| text.parse().unwrap_or(u32::MAX))
}

/// Plasma's lock screen with the changes made. `folder` has the add-on's own QML files.
fn patch(original: &str, settings: &Settings, folder: &Path) -> String {
    let seconds = settings.show_seconds;
    let top_left = settings.clock_top_left;
    let (mut in_timer, mut in_clock) = (false, false);
    let mut out = String::with_capacity(original.len() + 1024);

    for original_line in original.lines() {
        // No blur
        let mut line = original_line.replacen("WallpaperFader {", "NoBlurFader {", 1);
        let mut added = Vec::new();

        if line == IMPORT {
            // Qt rejects absolute paths in imports; a file: URL is required
            added.push(format!("import \"file:{}\"", folder.display()));
        }

        if in_timer || line.contains("id: fadeoutTimer") {
            in_timer = !line.contains("lockScreenRoot.blockUI");
            line = with_interval(&line, settings.hide_seconds * 1000);
            // Typing doesn't restart Plasma's hide timer, so without this the password box
            // would close while it has text in it
            line = line.replacen(
                "if (!lockScreenRoot.blockUI) {",
                "if (mainBlock.mainPasswordBox.text) { fadeoutTimer.restart() } else if (!lockScreenRoot.blockUI) {",
                1,
            );
        }

        if !settings.show_on_mouse_move {
            let shows = "uiVisible = seenPositionChange;";
            line = line.replacen(shows, &format!("// {shows}"), 1);
        }

        if settings.password_box_lower > 0 && line.ends_with("id: mainStack") {
            added.push(format!(
                "            y: Math.round(lockScreenRoot.height * {} / 100)",
                settings.password_box_lower
            ));
        }

        // Plasma's own clock already is a centered one without seconds
        if in_clock || (line.trim_start() == "Clock {" && (seconds || top_left)) {
            in_clock = line.trim_start() != "}";
            line = line.replacen("Clock {", "CustomClock {", 1);
            if line.ends_with("id: clock") {
                added.push(format!(
                    "            showSeconds: {seconds}; topLeft: {top_left}"
                ));
                if top_left {
                    added.push(
                        "            x: Math.round(parent.width * 0.04); y: Math.round(parent.height * 0.05)"
                            .into(),
                    );
                }
            }
            let code = line.trim_start();
            if top_left && (code.starts_with("anchors.horizontalCenter:") || code.starts_with("y:"))
            {
                line.insert_str(line.len() - code.len(), "// ");
            }
        }

        for line in std::iter::once(line).chain(added) {
            out += &line;
            out.push('\n');
        }
    }
    out + MARK + "\n"
}

/// Changes the number after the first `interval: `
fn with_interval(line: &str, milliseconds: u32) -> String {
    let Some((before, after)) = line.split_once("interval: ") else {
        return line.to_owned();
    };
    let after = after.trim_start_matches(|c: char| c.is_ascii_digit());
    format!("{before}interval: {milliseconds}{after}")
}

/// Where everything is
pub struct Files {
    /// Plasma's lock screen
    pub ui: PathBuf,
    /// The add-on's folder, which also keeps Plasma's original
    pub folder: PathBuf,
    pub conf: PathBuf,
}

impl Files {
    /// The variables are the ones the shell version had, for trying it on copies
    pub fn from_env() -> Self {
        let path = |name, default: &str| {
            std::env::var_os(name)
                .filter(|path| !path.is_empty())
                .map_or_else(|| default.into(), PathBuf::from)
        };
        Self {
            ui: path("LOCKDIR", PLASMA).join("LockScreenUi.qml"),
            folder: path("SRCDIR", FOLDER),
            conf: path("CONF", CONF),
        }
    }

    /// Patches the lock screen and returns what to tell the user. Not recognizing the lock
    /// screen isn't an error, because that would make pacman's update look failed.
    pub fn apply(&self) -> Result<Vec<String>, String> {
        let Self { ui, folder, conf } = self;
        let failed = |path: &Path| {
            let path = path.display().to_string();
            move |error: io::Error| format!("{path}: {error}")
        };
        if !ui.is_file() {
            return Ok(vec![format!("{} not found.", ui.display())]);
        }
        let settings = match fs::read(conf) {
            Ok(text) => Settings::parse(&String::from_utf8_lossy(&text)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Settings::default(),
            Err(error) => return Err(failed(conf)(error)),
        };

        // Always patch Plasma's original: save it when it's new, use the saved one otherwise
        let saved = folder.join("LockScreenUi.qml.orig");
        let current = fs::read_to_string(ui).map_err(failed(ui))?;
        let original = if current.contains(MARK) {
            fs::read_to_string(&saved).map_err(failed(&saved))?
        } else {
            replace(&saved, &current, ui).map_err(failed(&saved))?;
            current.clone()
        };

        let known = original.lines().any(|line| line == IMPORT);
        let mut messages = Vec::new();
        let wanted = if known {
            for part in PARTS.iter().filter(|part| !original.contains(**part)) {
                messages.push(format!("'{part}' not found; that part is skipped."));
            }
            messages.push("lock screen patched.".into());
            patch(&original, &settings, folder)
        } else {
            messages.push("Plasma's lock screen has changed; not patched.".into());
            original
        };
        if wanted != current {
            replace(ui, &wanted, ui).map_err(failed(ui))?;
        }
        Ok(messages)
    }
}

/// Writes a whole new file and then renames it, so the lock screen never sees half of one.
/// It gets the permissions of `like`.
fn replace(path: &Path, text: &str, like: &Path) -> io::Result<()> {
    let folder = path.parent().ok_or(io::ErrorKind::NotFound)?;
    let mut new = NamedTempFile::new_in(folder)?;
    new.write_all(text.as_bytes())?;
    new.as_file()
        .set_permissions(fs::metadata(like)?.permissions())?;
    // Reaches the disk before the rename does, in case the power goes out
    new.as_file().sync_all()?;
    new.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLASMA: &str = "\
import QtQuick
import org.kde.breeze.components

Item {
    Timer {
        id: fadeoutTimer
        interval: 10000
        onTriggered: {
            if (!lockScreenRoot.blockUI) {
                uiVisible = false;
            }
        }
    }
    Timer {
        interval: 3000
    }
    onPositionChanged: {
        uiVisible = seenPositionChange;
    }
    WallpaperFader {
        y: 1
    }
    Clock {
        id: clock
        y: 5
        anchors.horizontalCenter: parent.horizontalCenter
    }
    StackView {
        id: mainStack
        y: 2
    }
}
";

    const PATCHED: &str = "\
import QtQuick
import org.kde.breeze.components
import \"file:F\"

Item {
    Timer {
        id: fadeoutTimer
        interval: 5000
        onTriggered: {
            if (mainBlock.mainPasswordBox.text) { fadeoutTimer.restart() } else if (!lockScreenRoot.blockUI) {
                uiVisible = false;
            }
        }
    }
    Timer {
        interval: 3000
    }
    onPositionChanged: {
        // uiVisible = seenPositionChange;
    }
    NoBlurFader {
        y: 1
    }
    CustomClock {
        id: clock
            showSeconds: true; topLeft: true
            x: Math.round(parent.width * 0.04); y: Math.round(parent.height * 0.05)
        // y: 5
        // anchors.horizontalCenter: parent.horizontalCenter
    }
    StackView {
        id: mainStack
            y: Math.round(lockScreenRoot.height * 20 / 100)
        y: 2
    }
}
// patched by lockscreen-noblur
";

    #[test]
    fn makes_every_change() {
        let patched = patch(PLASMA, &Settings::default(), Path::new("F"));
        assert_eq!(patched, PATCHED);
    }

    #[test]
    fn plasma_settings_leave_those_parts_alone() {
        let settings = Settings::parse(
            "SHOW_ON_MOUSE_MOVE=yes\nPASSWORD_BOX_LOWER=0\nCLOCK_POSITION=center\nSHOW_SECONDS=no\n",
        );
        let patched = patch(PLASMA, &settings, Path::new("F"));
        for same in [
            "\n        uiVisible = seenPositionChange;\n",
            "\n    Clock {\n        id: clock\n        y: 5\n",
            "\n        id: mainStack\n        y: 2\n",
        ] {
            assert!(patched.contains(same), "{same}");
        }
    }

    #[test]
    fn a_centered_clock_keeps_its_place() {
        let settings = Settings::parse("CLOCK_POSITION=center");
        let patched = patch(PLASMA, &settings, Path::new("F"));
        assert!(patched.contains(
            "CustomClock {\n        id: clock\n            showSeconds: true; topLeft: false\n        y: 5\n"
        ));
    }

    #[test]
    fn reads_settings() {
        assert_eq!(Settings::parse(""), Settings::default());
        let settings = Settings::parse(
            "# HIDE_SECONDS=9\nHIDE_SECONDS=30 # longer\nSHOW_ON_MOUSE_MOVE=\"yes\"\n\
             CLOCK_POSITION='center'\nOTHER=1\nnonsense\nSHOW_SECONDS=no\nPASSWORD_BOX_LOWER=1\n\
             PASSWORD_BOX_LOWER=0\r\n",
        );
        assert_eq!(
            settings,
            Settings {
                hide_seconds: 30,
                show_on_mouse_move: true,
                password_box_lower: 0,
                clock_top_left: false,
                show_seconds: false,
            }
        );
    }

    #[test]
    fn keeps_numbers_in_range() {
        for (text, seconds, lower) in [
            ("", 5, 20),
            ("abc", 5, 20),
            ("-3", 5, 20),
            ("0", 5, 0),
            ("08", 8, 8),
            ("601", 600, 30),
            ("99999999999999999999", 600, 30),
        ] {
            let settings =
                Settings::parse(&format!("HIDE_SECONDS={text}\nPASSWORD_BOX_LOWER={text}\n"));
            assert_eq!(settings.hide_seconds, seconds, "{text}");
            assert_eq!(settings.password_box_lower, lower, "{text}");
        }
    }

    #[test]
    fn follows_plasma_updates_and_setting_changes() {
        let temp = tempfile::tempdir().unwrap();
        let files = Files {
            ui: temp.path().join("LockScreenUi.qml"),
            folder: temp.path().to_owned(),
            conf: temp.path().join("conf"),
        };
        let read = || fs::read_to_string(&files.ui).unwrap();
        let interval = |text: &str| text.contains("interval: 7000");

        assert!(files.apply().unwrap()[0].ends_with("not found."));
        fs::write(&files.ui, PLASMA).unwrap();
        assert_eq!(files.apply().unwrap(), ["lock screen patched."]);
        let first = read();
        files.apply().unwrap();
        assert_eq!(read(), first, "patching twice changes nothing");

        fs::write(&files.conf, "HIDE_SECONDS=7").unwrap();
        files.apply().unwrap();
        assert!(interval(&read()));

        // An update with a part missing
        fs::write(&files.ui, PLASMA.replace("id: mainStack", "id: other")).unwrap();
        assert_eq!(
            files.apply().unwrap(),
            [
                "'id: mainStack' not found; that part is skipped.",
                "lock screen patched."
            ]
        );
        assert!(interval(&read()) && read().contains("id: other"));

        // An update this doesn't know at all
        fs::write(&files.ui, "import Something\n").unwrap();
        assert!(files.apply().unwrap()[0].contains("not patched"));
        assert_eq!(read(), "import Something\n");

        // Without the original there's nothing to start from, so it isn't touched
        fs::write(&files.ui, MARK).unwrap();
        fs::remove_file(files.folder.join("LockScreenUi.qml.orig")).unwrap();
        assert!(files.apply().is_err());
        assert_eq!(read(), MARK);
    }
}
