use std::collections::VecDeque;

use super::*;
use crate::{addon::Machine, host::Run, lockscreen, picker::Key};
use std::{
    cell::Cell,
    fs, io,
    path::{Path, PathBuf},
};

use tempfile::TempDir;

/// A made-up computer. Installing and removing change it like the real programs would.
struct Fake {
    terminal: bool,
    root: bool,
    pacman: bool,
    machine: Machine,
    have: Vec<AddOn>,
    active: bool,
    app: bool,
    /// There is a newer version of this program
    outdated: bool,
    /// It can't be downloaded, or doesn't work here
    broken_update: bool,
    online: bool,
    /// What `git clone` gets, and what `makepkg` then found
    recipe: &'static str,
    signing_key: bool,
    package_info: &'static str,
    built: String,
    /// How often the CPU detection ran
    detections: Cell<u32>,
    /// Commands containing any of these fail
    failing: Vec<&'static str>,
    /// Files that are there
    files: Vec<(&'static str, &'static str)>,
    debug_package: bool,
    disk_full: bool,
    /// Real folders, which programs are told to build in
    home: TempDir,
    keys: VecDeque<Key>,
    ran: Vec<Run>,
    out: Vec<u8>,
    err: String,
}

impl Default for Fake {
    fn default() -> Self {
        Self {
            terminal: true,
            root: false,
            pacman: true,
            machine: Machine {
                arch: "x86_64".into(),
                display_manager: Some("/usr/lib/systemd/system/plasmalogin.service".into()),
                has_lock_screen: true,
            },
            have: vec![],
            active: true,
            app: false,
            outdated: false,
            broken_update: false,
            online: true,
            recipe: "build() {\n}\npackage() {\n}\n",
            signing_key: true,
            package_info: "Version : 6.8.4-2\n",
            built: String::new(),
            detections: Cell::new(0),
            failing: vec![],
            files: vec![("/proc/cpuinfo", "model name\t: Test CPU\n")],
            debug_package: false,
            disk_full: false,
            home: tempfile::tempdir().unwrap(),
            keys: VecDeque::new(),
            ran: vec![],
            out: vec![],
            err: String::new(),
        }
    }
}

impl Host for Fake {
    fn has_terminal(&self) -> bool {
        self.terminal
    }
    fn is_root(&self) -> bool {
        self.root
    }
    fn machine(&self) -> Machine {
        self.machine.clone()
    }
    fn exists(&self, path: &str) -> bool {
        let have = |addon| self.have.contains(&addon);
        match path {
            "/usr/bin/pacman" => self.pacman,
            rebuild::COMMAND => have(AddOn::LoginScreen),
            rebuild::ACTIVE => have(AddOn::LoginScreen) && self.active,
            lockscreen::COMMAND => have(AddOn::LockScreen),
            APP => self.app,
            _ => self.file(path).is_some(),
        }
    }
    fn this_app(&self) -> io::Result<Vec<u8>> {
        Ok(b"THIS".into())
    }
    fn newer_app(&mut self, _: &Path) -> Result<Option<PathBuf>> {
        if self.broken_update {
            return failed("Couldn't update.");
        }
        Ok(self.outdated.then(|| "NEW".into()))
    }
    fn run_app(&mut self, app: &Path, args: &[String]) -> Result<bool> {
        self.out
            .extend(format!("{} {args:?}", app.display()).bytes());
        Ok(true)
    }
    fn file(&self, path: &str) -> Option<String> {
        let (_, text) = self.files.iter().find(|(name, _)| *name == path)?;
        Some((*text).into())
    }
    fn output(&self, run: &Run) -> String {
        let line = line(run);
        match line.split(' ').next().unwrap() {
            "/usr/lib/ld-linux-x86-64.so.2" => {
                self.detections.update(|count| count + 1);
                "  x86-64-v3 (supported, searched)\n  x86-64-v2 (supported, searched)\n".into()
            }
            "sha256sum" => "abc123  file\n".into(),
            "pacman" if line.contains("-Si") => self.package_info.into(),
            "pacman" if line.contains("-Qq") && self.have.contains(&AddOn::SoundFormat) => {
                "plasma-sound-format\n".into()
            }
            "pacman" if line.contains("-debug") && self.debug_package => {
                "plasma-login-manager-debug 6.8.3-1.99\n".into()
            }
            _ => String::new(),
        }
    }
    fn user_folder(&self, _: &str, default: &str) -> PathBuf {
        self.home.path().join(default)
    }
    fn temp_folder(&mut self) -> Result<TempDir> {
        if self.disk_full {
            return failed("cache: no space left");
        }
        Ok(tempfile::tempdir_in(self.home.path())?)
    }
    fn project(&mut self) -> Result<PathBuf> {
        if self.online {
            Ok("P".into())
        } else {
            failed("Couldn't download.")
        }
    }
    fn run(&mut self, run: &Run) -> Result<bool> {
        let line = line(run);
        self.ran.push(run.clone());
        if self.failing.iter().any(|part| line.contains(part)) {
            return Ok(false);
        }
        let folder = run.args.last().map(Path::new);
        if let (true, Some(folder)) = (line.starts_with("git clone"), folder) {
            fs::create_dir_all(folder.join("keys/pgp"))?;
            let key = if self.signing_key {
                "kde.asc"
            } else {
                "README"
            };
            fs::write(folder.join("keys/pgp").join(key), "")?;
            fs::write(folder.join("PKGBUILD"), self.recipe)?;
        }
        if line == "makepkg -si" {
            self.built = fs::read_to_string(run.dir.as_ref().unwrap().join("PKGBUILD"))?;
        }
        for (addon, install, remove) in [
            (
                AddOn::LoginScreen,
                "makepkg -si",
                "sudo rm -rf /usr/local/share/plasma-login",
            ),
            (
                AddOn::LockScreen,
                LOCK_INSTALL[4],
                "sudo rm -rf /usr/local/share/lockscreen",
            ),
            (
                AddOn::SoundFormat,
                "makepkg -sif",
                "sudo pacman -R plasma-sound-format",
            ),
        ] {
            if line == install && !self.have.contains(&addon) {
                self.have.push(addon);
            }
            if line.starts_with(remove) {
                self.have.retain(|have| *have != addon);
            }
        }
        if line == INSTALL_APP[0] {
            self.app = true;
        }
        if line.starts_with("sudo rm -f /usr/local/bin/plasma-extras") {
            self.app = false;
        }
        Ok(true)
    }
    fn read_key(&mut self) -> Result<Key> {
        self.keys.pop_front().ok_or(Stop::Signal(2))
    }
    fn out(&mut self) -> &mut dyn io::Write {
        &mut self.out
    }
    fn error(&mut self, message: &str) -> io::Result<()> {
        self.err += message;
        self.err.push('\n');
        Ok(())
    }
}

/// The command as text, with / on Windows too, and TEMP for the folder it builds in
fn line(run: &Run) -> String {
    let words = run.to_string().replace('\\', "/");
    let words = words
        .split(' ')
        .map(|word| match word.rsplit_once("/.tmp") {
            Some((_, rest)) => rest
                .split_once('/')
                .map_or("TEMP".into(), |(_, file)| format!("TEMP/{file}")),
            None => word.to_owned(),
        });
    words.collect::<Vec<_>>().join(" ")
}

impl Fake {
    fn start(&mut self, args: &[&str]) -> Result<bool> {
        let args: Vec<_> = args.iter().map(ToString::to_string).collect();
        App {
            host: self,
            style: Style::default(),
        }
        .start(&args)
    }
    fn lines(&self) -> Vec<String> {
        self.ran.iter().map(line).collect()
    }
    fn text(&self) -> String {
        String::from_utf8(self.out.clone()).unwrap()
    }
}

const LOCK_INSTALL: [&str; 5] = [
    "sudo install -Dm644 P/lockscreen-noblur/NoBlurFader.qml /usr/local/share/lockscreen-noblur/NoBlurFader.qml",
    "sudo install -Dm644 P/lockscreen-noblur/CustomClock.qml /usr/local/share/lockscreen-noblur/CustomClock.qml",
    "sudo install -Dm755 /dev/stdin /usr/local/bin/lockscreen-noblur-apply",
    "sudo install -Dm644 P/lockscreen-noblur/zz-lockscreen-noblur.hook /etc/pacman.d/hooks/zz-lockscreen-noblur.hook",
    "sudo /usr/local/bin/lockscreen-noblur-apply",
];
const LOCK_CONF: &str =
    "sudo install -Dm644 P/lockscreen-noblur/lockscreen-noblur.conf /etc/lockscreen-noblur.conf";
const LOCK_REMOVE: &str = "sudo rm -rf /usr/local/share/lockscreen-noblur /usr/local/bin/lockscreen-noblur-apply /etc/pacman.d/hooks/zz-lockscreen-noblur.hook /etc/lockscreen-noblur.conf";
const LOGIN_INSTALL: [&str; 8] = [
    "sudo install -Dm644 P/plasma-login-custom/custom-options.patch /usr/local/share/plasma-login-custom/custom-options.patch",
    "sudo install -Dm755 /dev/stdin /usr/local/bin/plasma-login-custom-rebuild",
    "sudo install -Dm644 P/plasma-login-custom/zz-plasma-login-custom.hook /etc/pacman.d/hooks/zz-plasma-login-custom.hook",
    "sudo pacman -S --needed base-devel git",
    "git clone --depth 1 https://gitlab.archlinux.org/archlinux/packaging/packages/plasma-login-manager.git TEMP/plasma-login-manager",
    "cp /usr/local/share/plasma-login-custom/custom-options.patch TEMP/plasma-login-manager/custom-options.patch",
    "gpg --quiet --import TEMP/plasma-login-manager/keys/pgp/kde.asc",
    "makepkg -si",
];
const SOUND_INSTALL: [&str; 2] = ["sudo pacman -S --needed base-devel", "makepkg -sif"];
const SOUND_REMOVE: [&str; 2] = [
    "sudo pacman -R plasma-sound-format",
    "systemctl --user restart wireplumber.service",
];
const INSTALL_APP: [&str; 2] = [
    "sudo install -Dm755 /dev/stdin /usr/local/bin/plasma-extras",
    "sudo install -Dm644 /dev/stdin /usr/local/share/applications/plasma-extras.desktop",
];

#[test]
fn installs_in_the_order_given() {
    let mut pc = Fake::default();
    assert!(
        pc.start(&["install", "lock-screen", "login-screen"])
            .unwrap()
    );
    let mut expected = LOCK_INSTALL.to_vec();
    expected.insert(2, LOCK_CONF);
    expected.extend(LOGIN_INSTALL);
    expected.extend(INSTALL_APP);
    assert_eq!(pc.lines(), expected);
    let copies: Vec<_> = pc
        .ran
        .iter()
        .filter(|run| line(run).contains("-Dm755"))
        .collect();
    assert_eq!(copies.len(), 3);
    assert!(
        copies
            .iter()
            .all(|run| run.input.as_deref() == Some(b"THIS"))
    );
    let entry = str::from_utf8(pc.ran.last().unwrap().input.as_deref().unwrap()).unwrap();
    assert!(
        entry.starts_with("[Desktop Entry]\n")
            && entry.contains("\nExec=/usr/local/bin/plasma-extras\n")
    );
}

#[test]
fn one_failure_does_not_stop_the_rest() {
    let mut pc = Fake {
        failing: vec!["makepkg"],
        ..Fake::default()
    };
    assert!(
        !pc.start(&["install", "sound-format", "lock-screen"])
            .unwrap()
    );
    let text = pc.text();
    assert!(text.contains("Installed Lock screen: press Meta+L"));
    assert!(text.contains("Failed Sound Format: the reason is in the messages above."));
    assert!(text.contains("  sudo pacman -Syu"));
    assert!(pc.app);
}

#[test]
fn nothing_installed_leaves_the_app_menu_alone() {
    let mut pc = Fake {
        failing: vec!["NoBlurFader"],
        ..Fake::default()
    };
    assert!(!pc.start(&["install", "lock-screen"]).unwrap());
    assert_eq!(pc.lines(), [LOCK_INSTALL[0]]);
    assert!(!pc.text().contains("To update or remove"));
}

#[test]
fn a_failed_app_menu_entry_is_only_mentioned() {
    let mut pc = Fake {
        failing: vec!["-Dm755 /dev/stdin /usr/local/bin/plasma-extras"],
        ..Fake::default()
    };
    assert!(pc.start(&["install", "lock-screen"]).unwrap());
    assert!(
        pc.text()
            .contains("Couldn't add Plasma Extras to the application menu.")
    );
    assert_eq!(
        pc.lines().last().unwrap(),
        INSTALL_APP[0],
        "the entry isn't added without the app"
    );
}

#[test]
fn update_covers_what_is_installed() {
    let mut pc = Fake {
        have: vec![AddOn::SoundFormat, AddOn::LoginScreen],
        ..Fake::default()
    };
    assert!(pc.start(&["update"]).unwrap());
    assert_eq!(pc.lines()[..8], LOGIN_INSTALL);
    assert_eq!(pc.lines()[8..10], SOUND_INSTALL);
    let mut empty = Fake::default();
    assert!(!empty.start(&["update"]).unwrap());
    assert_eq!(empty.err, "No add-ons are installed yet.\n");
}

#[test]
fn removing_the_last_one_removes_the_app() {
    let mut pc = Fake {
        have: vec![AddOn::LockScreen, AddOn::SoundFormat],
        app: true,
        ..Fake::default()
    };
    assert!(pc.start(&["remove", "lock-screen"]).unwrap());
    assert_eq!(pc.lines(), [LOCK_REMOVE]);
    assert!(pc.start(&["remove", "sound-format"]).unwrap());
    assert_eq!(
        pc.lines()[1..],
        [
            SOUND_REMOVE[0],
            SOUND_REMOVE[1],
            "sudo rm -f /usr/local/bin/plasma-extras /usr/local/share/applications/plasma-extras.desktop"
        ]
    );
    assert!(!pc.app);
}

#[test]
fn a_failed_removal_keeps_the_app() {
    let mut pc = Fake {
        have: vec![AddOn::SoundFormat],
        app: true,
        failing: vec!["pacman -R"],
        ..Fake::default()
    };
    assert!(!pc.start(&["remove", "sound-format"]).unwrap());
    assert!(pc.app);
}

#[test]
fn refusals_run_nothing() {
    let sddm = Machine {
        display_manager: None,
        ..Fake::default().machine
    };
    let cases: [(Fake, &[&str], &str); 7] = [
        (
            Fake {
                root: true,
                ..Fake::default()
            },
            &["status"],
            "Run this as your normal user, without sudo.",
        ),
        (
            Fake {
                pacman: false,
                ..Fake::default()
            },
            &["update"],
            "This only works on CachyOS, Arch and systems based on them.",
        ),
        (
            Fake::default(),
            &["remove", "sound-format"],
            "Sound Format isn't installed.",
        ),
        (
            Fake {
                machine: sddm,
                ..Fake::default()
            },
            &["install", "lock-screen", "login-screen"],
            "Login screen can't be installed: this computer doesn't use Plasma Login Manager.",
        ),
        (
            Fake {
                online: false,
                ..Fake::default()
            },
            &["install", "lock-screen"],
            "Couldn't download.",
        ),
        (
            Fake {
                root: true,
                ..Fake::default()
            },
            &["nonsense"],
            "Unknown command 'nonsense'. See: plasma-extras help",
        ),
        (
            Fake::default(),
            &["install"],
            "Name the add-ons to install: login-screen lock-screen sound-format",
        ),
    ];
    for (mut pc, args, message) in cases {
        assert!(!pc.start(args).unwrap());
        assert_eq!(pc.err, format!("{message}\n"));
        assert!(pc.ran.is_empty());
    }
}

#[test]
fn an_installed_add_on_can_be_updated_even_if_blocked_now() {
    let mut pc = Fake {
        have: vec![AddOn::LoginScreen],
        ..Fake::default()
    };
    pc.machine.display_manager = None;
    assert!(pc.start(&["install", "login-screen"]).unwrap());
}

#[test]
fn status_lines() {
    let mut pc = Fake {
        have: vec![AddOn::LoginScreen, AddOn::SoundFormat],
        active: false,
        online: false,
        ..Fake::default()
    };
    pc.machine.has_lock_screen = false;
    assert!(pc.start(&["status"]).unwrap());
    assert_eq!(
        pc.text(),
        "Login screen  not active; choose Update or repair to turn it on\n\
         Lock screen   KDE Plasma's lock screen wasn't found\n\
         Sound Format  installed\n"
    );
}

#[test]
fn without_a_terminal_the_menu_is_help_and_a_failure() {
    let mut pc = Fake {
        terminal: false,
        root: true,
        ..Fake::default()
    };
    assert!(!pc.start(&[]).unwrap());
    assert_eq!(pc.text(), cli::usage());
    let mut pc = Fake {
        terminal: false,
        root: true,
        ..Fake::default()
    };
    assert!(pc.start(&["help"]).unwrap());
}

#[test]
fn menu_installs_what_is_ticked_then_quits() {
    use Key::{Back, Down, Enter, Space};
    let mut pc = Fake {
        // Install add-ons, tick the second, continue, back to the menu, quit
        keys: [Enter, Down, Space, Enter, Key::Other, Enter, Back].into(),
        ..Fake::default()
    };
    assert!(pc.start(&[]).unwrap());
    assert_eq!(pc.have, [AddOn::LockScreen]);
    assert!(pc.keys.is_empty());
    let text = pc.text();
    let screens: Vec<_> = text.split("\x1b[H\x1b[2J").collect();
    assert_eq!(screens.len(), 3, "starts empty, then two menus");
    assert!(screens[1].contains("  Your CPU      Test CPU\n  Best build    x86-64-v3 (CPUs with AVX2), picked automatically\n"));
    assert!(!screens[1].contains("Remove add-ons"));
    assert!(
        screens[2].contains("Lock screen   installed\n") && screens[2].contains("Remove add-ons")
    );
    assert_eq!(
        text.matches("\x1b[?25l").count(),
        text.matches("\x1b[?25h").count()
    );
}

#[test]
fn menu_goes_back_from_a_list_without_doing_anything() {
    let mut pc = Fake {
        keys: [Key::Enter, Key::Space, Key::Back, Key::Back].into(),
        ..Fake::default()
    };
    assert!(pc.start(&[]).unwrap());
    assert!(pc.ran.is_empty());
}

#[test]
fn menu_without_anything_to_install_has_no_install_line() {
    let mut pc = Fake {
        have: AddOn::ALL.to_vec(),
        keys: [Key::Back].into(),
        ..Fake::default()
    };
    pc.start(&[]).unwrap();
    assert!(
        !pc.text().contains("Install add-ons")
            && pc.text().contains("Update or repair what I have")
    );
}

#[test]
fn failures_in_the_menu_wait_before_closing() {
    let mut pc = Fake {
        online: false,
        keys: [Key::Enter].into(),
        ..Fake::default()
    };
    assert!(!pc.start(&[]).unwrap());
    assert!(pc.text().contains("Press Enter to close."));
    assert!(pc.keys.is_empty());
}

#[test]
fn ctrl_c_brings_the_cursor_back() {
    let mut pc = Fake::default(); // No keys left means interrupted
    assert!(matches!(pc.start(&[]), Err(Stop::Signal(2))));
    assert!(pc.text().ends_with("\x1b[?25h"));
}

#[test]
fn arm_shows_no_best_build() {
    let mut pc = Fake {
        keys: [Key::Back].into(),
        ..Fake::default()
    };
    pc.machine.arch = "aarch64".into();
    pc.start(&[]).unwrap();
    assert!(!pc.text().contains("Best build"));
}

#[test]
fn stopping_in_a_list_restores_the_terminal() {
    // No keys are left, which the made-up computer treats as Ctrl+C
    for keys in [vec![], vec![Key::Enter, Key::Space]] {
        let mut pc = Fake {
            keys: keys.into(),
            ..Fake::default()
        };
        assert!(matches!(pc.start(&[]), Err(Stop::Signal(2))));
        assert!(pc.text().ends_with("\x1b[?7h\x1b[?25h"));
    }
}

#[test]
fn detects_the_cpu_once() {
    let mut pc = Fake {
        // Help, back to the menu, quit
        keys: [Key::Down, Key::Enter, Key::Enter, Key::Back].into(),
        ..Fake::default()
    };
    assert!(pc.start(&[]).unwrap());
    assert_eq!(pc.text().matches("Your CPU").count(), 2);
    assert_eq!(pc.detections.get(), 1);
}

#[test]
fn lists_are_redrawn_in_place() {
    let mut pc = Fake {
        // Three options in the menu, then three add-ons and the hint line
        keys: [
            Key::Down,
            Key::Up,
            Key::Enter,
            Key::Down,
            Key::Back,
            Key::Back,
        ]
        .into(),
        ..Fake::default()
    };
    assert!(pc.start(&[]).unwrap());
    assert_eq!(pc.text().matches("\x1b[3A").count(), 2);
    assert_eq!(pc.text().matches("\x1b[4A").count(), 1);
}

#[test]
fn refuses_before_downloading() {
    for args in [&["update"][..], &["remove", "lock-screen"]] {
        let mut pc = Fake {
            online: false,
            ..Fake::default()
        };
        assert!(!pc.start(args).unwrap());
        assert!(pc.err.contains("installed"), "{}", pc.err);
    }
}

#[test]
fn a_newer_version_takes_over() {
    let cases: [(&[&str], &str); 2] = [
        (&[], "NEW []"),
        (
            &["install", "lock-screen"],
            r#"NEW ["install", "lock-screen"]"#,
        ),
    ];
    for (args, expected) in cases {
        let mut pc = Fake {
            outdated: true,
            ..Fake::default()
        };
        assert!(pc.start(args).unwrap());
        assert_eq!(pc.text(), expected);
        assert!(pc.ran.is_empty());
    }
}

#[test]
fn a_lock_screen_that_cannot_be_patched_is_a_failure() {
    let mut pc = Fake {
        failing: vec!["noblur-apply"],
        ..Fake::default()
    };
    assert!(!pc.start(&["install", "lock-screen"]).unwrap());
    assert!(pc.text().contains("Failed Lock screen"));
}

#[test]
fn builds_the_login_screen_with_the_patch() {
    let mut pc = Fake::default();
    assert!(pc.start(&["install", "login-screen"]).unwrap());
    for line in [
        "_arch_build() {",
        "pkgrel=2.99",
        "sha256sums+=(abc123)",
        "  CFLAGS+=\" -march=x86-64-v3 -mtune=native\"",
    ] {
        assert!(pc.built.lines().any(|built| built == line), "{line}");
    }
    assert!(
        pc.text()
            .contains("Your CPU: Test CPU\nBuilding for: x86-64-v3\n")
    );
    let left = fs::read_dir(pc.home.path()).unwrap().count();
    assert_eq!(left, 0, "no build files stay behind");
}

#[test]
fn an_unknown_recipe_is_not_built() {
    let mut pc = Fake {
        recipe: "pkgrel=1\n",
        ..Fake::default()
    };
    // The other add-on still gets its turn
    assert!(
        !pc.start(&["install", "login-screen", "sound-format"])
            .unwrap()
    );
    assert_eq!(
        pc.err,
        "Arch's build recipe has changed shape; not building.\n"
    );
    assert_eq!(pc.have, [AddOn::SoundFormat]);
}

#[test]
fn the_rebuild_command() {
    let rebuild = |pc: &mut Fake, args: &[&str]| {
        let args: Vec<_> = args.iter().map(ToString::to_string).collect();
        let style = Style::default();
        App { host: pc, style }.start_rebuild(&args).unwrap()
    };
    let mut pc = Fake::default();
    assert!(rebuild(&mut pc, &["detect"]));
    assert_eq!(pc.text(), "x86-64-v3\n");
    assert!(pc.ran.is_empty());

    assert!(rebuild(&mut pc, &["x86-64-v2"]));
    assert_eq!(pc.lines(), LOGIN_INSTALL[3..]);
    assert!(pc.built.contains("-march=x86-64-v2 ") && pc.text().contains("\nDone (x86-64-v2). "));

    for (target, message) in [
        ("znver4", "This CPU can't run code built for znver4,"),
        ("x86-64-v9", "Unknown CPU target 'x86-64-v9'."),
    ] {
        let mut pc = Fake::default();
        assert!(!rebuild(&mut pc, &[target]));
        assert!(pc.err.starts_with(message) && pc.ran.is_empty());
    }
    let mut pc = Fake {
        root: true,
        ..Fake::default()
    };
    assert!(!rebuild(&mut pc, &[]) && pc.ran.is_empty());
}

#[test]
fn removing_puts_back_only_what_was_replaced() {
    let screen =
        "/usr/share/plasma/shells/org.kde.plasma.desktop/contents/lockscreen/LockScreenUi.qml";
    let mut pc = Fake {
        have: vec![AddOn::LoginScreen, AddOn::LockScreen],
        files: vec![
            (screen, "x\n// patched by lockscreen-noblur\n"),
            (lockscreen::ORIGINAL, "x\n"),
        ],
        debug_package: true,
        online: false, // Nothing is needed from the internet
        ..Fake::default()
    };
    assert!(
        pc.start(&["remove", "login-screen", "lock-screen"])
            .unwrap()
    );
    let restore =
        format!("sudo cp /usr/local/share/lockscreen-noblur/LockScreenUi.qml.orig {screen}");
    assert_eq!(
        pc.lines(),
        [
            "sudo rm -f /etc/pacman.d/hooks/zz-plasma-login-custom.hook",
            "sudo pacman -S plasma-login-manager",
            "sudo pacman -R plasma-login-manager-debug",
            "sudo rm -rf /usr/local/share/plasma-login-custom /usr/local/bin/plasma-login-custom-rebuild",
            &restore,
            LOCK_REMOVE,
        ]
    );

    // KDE updates already put its own back
    let mut pc = Fake {
        have: vec![AddOn::LoginScreen, AddOn::LockScreen],
        active: false,
        files: vec![(screen, "x\n")],
        ..Fake::default()
    };
    assert!(
        pc.start(&["remove", "login-screen", "lock-screen"])
            .unwrap()
    );
    assert!(
        !pc.lines()
            .iter()
            .any(|line| line.contains("pacman -") || line.contains(" cp "))
    );
}

#[test]
fn a_lock_screen_that_cannot_be_restored_keeps_its_backup() {
    let mut pc = Fake {
        have: vec![AddOn::LockScreen],
        files: vec![
            (lockscreen::ORIGINAL, "x\n"),
            (
                "/usr/share/plasma/shells/org.kde.plasma.desktop/contents/lockscreen/LockScreenUi.qml",
                "// patched by lockscreen-noblur",
            ),
        ],
        failing: vec!["sudo cp"],
        ..Fake::default()
    };
    assert!(!pc.start(&["remove", "lock-screen"]).unwrap());
    assert_eq!(pc.ran.len(), 1, "the original isn't deleted");
}

#[test]
fn lock_screen_settings_are_kept_and_the_first_version_cleaned_up() {
    let mut pc = Fake {
        files: vec![
            ("/etc/lockscreen-noblur.conf", "HIDE_SECONDS=9"),
            (
                "/usr/share/plasma/shells/org.kde.plasma.desktop/contents/lockscreen/NoBlurFader.qml",
                "",
            ),
        ],
        ..Fake::default()
    };
    assert!(pc.start(&["install", "lock-screen"]).unwrap());
    let lines = pc.lines();
    assert!(!lines.iter().any(|line| line == LOCK_CONF));
    let clean = lines
        .iter()
        .position(|line| line == "sudo pacman -S plasma-desktop")
        .unwrap();
    assert!(lines[clean - 1].starts_with("sudo rm -f /usr/share/plasma/"));
    assert!(
        lines
            .iter()
            .position(|line| line == LOCK_INSTALL[4])
            .unwrap()
            > clean
    );
}

#[test]
fn removing_sound_format_forgets_its_settings() {
    let mut pc = Fake {
        have: vec![AddOn::SoundFormat],
        failing: vec!["systemctl"],
        ..Fake::default()
    };
    let config = pc.home.path().join(".config");
    let rule = config.join("wireplumber/wireplumber.conf.d/90-sound-format.conf");
    fs::create_dir_all(rule.parent().unwrap()).unwrap();
    for file in [&rule, &config.join("soundformatrc"), &config.join("other")] {
        fs::write(file, "").unwrap();
    }
    assert!(pc.start(&["remove", "sound-format"]).unwrap());
    assert!(!rule.exists() && !config.join("soundformatrc").exists());
    assert!(config.join("other").exists());
    assert!(
        pc.text()
            .contains("Restart the computer to put your sound devices back")
    );
}

#[test]
fn a_full_disk_fails_only_what_needs_it() {
    let mut pc = Fake {
        disk_full: true,
        ..Fake::default()
    };
    assert!(
        !pc.start(&["install", "sound-format", "lock-screen"])
            .unwrap()
    );
    assert_eq!(pc.err, "cache: no space left\n");
    assert_eq!(pc.have, [AddOn::LockScreen]);
}

#[test]
fn a_failed_update_is_shown_and_this_version_carries_on() {
    let mut pc = Fake {
        broken_update: true,
        // Continue, then quit
        keys: [Key::Enter, Key::Back].into(),
        ..Fake::default()
    };
    assert!(pc.start(&[]).unwrap());
    assert_eq!(pc.err, "Couldn't update.\n");
    let (before, menu) = pc
        .text()
        .split_once("\x1b[H\x1b[2J")
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .unwrap();
    assert!(before.contains("Press Enter to continue.") && menu.contains("Install add-ons"));

    let mut pc = Fake {
        broken_update: true,
        ..Fake::default()
    };
    assert!(pc.start(&["install", "lock-screen"]).unwrap());
    assert_eq!(pc.have, [AddOn::LockScreen]);
}

#[test]
fn builds_nothing_without_signing_keys() {
    let mut pc = Fake {
        signing_key: false,
        ..Fake::default()
    };
    assert!(!pc.start(&["install", "login-screen"]).unwrap());
    assert!(pc.err.contains("no signing keys"));
    assert!(!pc.lines().iter().any(|line| line.starts_with("gpg")));
    assert!(pc.built.is_empty());
}

#[test]
fn an_unknown_release_number_counts_as_the_first() {
    let mut pc = Fake {
        package_info: "",
        ..Fake::default()
    };
    assert!(pc.start(&["install", "login-screen"]).unwrap());
    assert!(pc.built.contains("\npkgrel=1.99\n"));
}

#[test]
fn a_lost_original_lock_screen_comes_from_plasma() {
    let patched = || Fake {
        have: vec![AddOn::LockScreen],
        files: vec![
            (lockscreen::SCREEN, lockscreen::MARK),
            (lockscreen::CONF, ""),
        ],
        ..Fake::default()
    };
    let mut pc = patched();
    assert!(pc.start(&["remove", "lock-screen"]).unwrap());
    let hook = "sudo rm -f /etc/pacman.d/hooks/zz-lockscreen-noblur.hook";
    let plasma = "sudo pacman -S plasma-desktop";
    assert_eq!(pc.lines(), [hook, plasma, LOCK_REMOVE]);

    let mut pc = patched();
    assert!(pc.start(&["install", "lock-screen"]).unwrap());
    assert_eq!(pc.lines()[2], plasma);
    assert_eq!(pc.lines()[5], LOCK_INSTALL[4]);
}

#[test]
fn sound_settings_that_stay_are_not_reported_as_removed() {
    let mut pc = Fake {
        have: vec![AddOn::SoundFormat],
        ..Fake::default()
    };
    // A folder can't be removed as a file
    fs::create_dir_all(pc.home.path().join(".config/soundformatrc")).unwrap();
    assert!(!pc.start(&["remove", "sound-format"]).unwrap());
    assert!(pc.err.contains("soundformatrc: "));
    assert!(!pc.text().contains("automatic formats again"));
}
