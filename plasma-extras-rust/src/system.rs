//! The real computer.

use std::{
    env, fs,
    io::{self, BufWriter, IsTerminal, Stdout, Write},
    os::unix::{fs::PermissionsExt, process::ExitStatusExt},
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    thread,
};

use rustix::process::{Pid, Signal, kill_process};
use signal_hook::consts::{SIGHUP, SIGINT, SIGQUIT};
use tempfile::{NamedTempFile, TempDir};

use crate::{
    addon::Machine,
    host::{Host, Result, Run, Stop, failed},
    lockscreen,
    picker::Key,
    signals::Signals,
    terminal::Terminal,
    update::{RELEASE_FILE, Release},
};

const SOURCE: &str =
    "https://github.com/SugarButterBuns/plasma-extras/archive/refs/heads/main.tar.gz";

pub struct System {
    out: BufWriter<Stdout>,
    signals: Signals,
    /// Only while the menu reads keys: other programs need a normal terminal
    terminal: Option<Terminal>,
    /// The download. Dropping it deletes the folder, so it has to live as long as the app.
    download: Option<TempDir>,
}

impl System {
    pub fn new() -> io::Result<Self> {
        Ok(Self {
            out: BufWriter::new(io::stdout()),
            signals: Signals::new()?,
            terminal: None,
            download: None,
        })
    }

    fn download(&mut self) -> Result<PathBuf> {
        let Ok(temp) = tempfile::tempdir() else {
            return failed("Couldn't make a temporary folder.");
        };
        let archive = temp.path().join("extras.tar.gz");
        let project = temp.path().join("extras");
        self.download = Some(temp);
        writeln!(self.out, "Getting the newest version...")?;

        let tar = Run::new("tar", ["--strip-components=1", "-xzf"])
            .arg(&archive)
            .arg("-C")
            .arg(&project);
        if self.fetch(SOURCE, &archive)?
            && fs::create_dir(&project).is_ok()
            && self.run(&tar)?
            && has_addons(&project)
        {
            return Ok(project);
        }
        failed("Couldn't download Plasma Extras. Check your internet connection and try again.")
    }

    fn fetch(&mut self, url: &str, file: &Path) -> Result<bool> {
        let curl = Run::new("curl", ["-fsSL", "--retry", "2", "-o"]);
        self.run(&curl.arg(file).arg(url))
    }

    /// Waits for a program. When this app is asked to end, `pass_on` ends the program too
    /// instead of leaving it behind.
    fn wait_for(&mut self, mut child: Child, pass_on: bool) -> Result<ExitStatus> {
        loop {
            let status = child.try_wait()?;
            let signal = self.signals.pending();
            match (status, signal) {
                (Some(status), None) => return Ok(status),
                // The keyboard sends these to the program too. It may finish by itself, as
                // sudo does at its password prompt, and then it only failed.
                (Some(status), Some(key @ (SIGINT | SIGQUIT))) if status.signal() != signal => {
                    self.signals.clear(key);
                    return Ok(status);
                }
                (Some(_), Some(signal)) => return stopped_by(signal),
                (None, Some(signal)) if !matches!(signal, SIGINT | SIGQUIT) => {
                    if !pass_on {
                        return stopped_by(signal);
                    }
                    let signal = Signal::from_named_raw(signal).unwrap_or(Signal::TERM);
                    kill_process(Pid::from_child(&child), signal).map_err(io::Error::from)?;
                    self.signals.wait(None, 1000)?
                }
                // Its end is a signal too. The time limit helps if this app was started with
                // those blocked.
                (None, _) => self.signals.wait(None, 1000)?,
            };
        }
    }
}

/// Whether `file` is what was released, and runs on this computer
fn works(file: &Path, release: &Release) -> bool {
    let matches = Command::new("sha256sum")
        .arg(file)
        .output()
        .is_ok_and(|output| output.stdout.starts_with(release.sha256.as_bytes()));
    // It might need newer system libraries than the ones here
    matches
        && fs::set_permissions(file, fs::Permissions::from_mode(0o755)).is_ok()
        && Command::new(file)
            .arg("help")
            .output()
            .is_ok_and(|output| output.status.success())
}

/// Puts `new` in place of this program's file. The rename does it in one step, so there's
/// always a whole file there.
fn replace_this_app(new: &Path) -> io::Result<()> {
    let exe = env::current_exe()?;
    let folder = exe.parent().ok_or(io::ErrorKind::NotFound)?;
    let copy = NamedTempFile::new_in(folder)?;
    fs::copy(new, copy.path())?;
    copy.persist(exe)?;
    Ok(())
}

fn stopped_by<T>(signal: i32) -> Result<T> {
    Err(Stop::Signal(u8::try_from(signal).unwrap_or_default()))
}

fn has_addons(folder: &Path) -> bool {
    folder.join("sound-format/PKGBUILD").is_file()
}

impl Host for System {
    fn has_terminal(&self) -> bool {
        // /dev/tty only opens for a program that has a terminal to read keys from
        self.out.get_ref().is_terminal() && fs::File::open("/dev/tty").is_ok()
    }

    fn is_root(&self) -> bool {
        rustix::process::geteuid().is_root()
    }

    fn machine(&self) -> Machine {
        let arch = rustix::system::uname()
            .machine()
            .to_string_lossy()
            .into_owned();
        Machine {
            arch,
            display_manager: fs::read_link("/etc/systemd/system/display-manager.service").ok(),
            has_lock_screen: Path::new(lockscreen::SCREEN).is_file(),
        }
    }

    fn exists(&self, path: &str) -> bool {
        Path::new(path).exists()
    }

    fn this_app(&self) -> io::Result<Vec<u8>> {
        // Works even after the file was removed, as "Remove add-ons" does
        fs::read("/proc/self/exe")
    }

    fn file(&self, path: &str) -> Option<String> {
        let bytes = fs::read(path).ok()?;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }

    fn output(&self, run: &Run) -> String {
        let output = Command::new(run.program)
            .args(&run.args)
            .env("LC_ALL", "C")
            .output();
        output.map_or_else(
            |_| String::new(),
            |output| String::from_utf8_lossy(&output.stdout).into_owned(),
        )
    }

    fn user_folder(&self, variable: &str, default: &str) -> PathBuf {
        env::var_os(variable)
            .filter(|folder| !folder.is_empty())
            .map_or_else(
                || env::home_dir().unwrap_or_default().join(default),
                PathBuf::from,
            )
    }

    fn temp_folder(&mut self) -> Result<TempDir> {
        let cache = self.user_folder("XDG_CACHE_HOME", ".cache");
        fs::create_dir_all(&cache).map_err(Stop::at(&cache))?;
        tempfile::Builder::new()
            .prefix("plasma-extras-")
            .tempdir_in(&cache)
            .map_err(Stop::at(&cache))
    }

    fn project(&mut self) -> Result<PathBuf> {
        let beside = env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(Path::to_owned))
            .filter(|folder| has_addons(folder));
        match beside {
            Some(folder) => Ok(folder),
            None => self.download(),
        }
    }

    fn newer_app(&mut self, project: &Path) -> Result<Option<PathBuf>> {
        // Beside the add-ons, this app belongs to them. Releases are built for x86-64 only.
        if self.download.is_none() || !cfg!(target_arch = "x86_64") {
            return Ok(None);
        }
        let Some(release) = fs::read_to_string(project.join(RELEASE_FILE))
            .ok()
            .and_then(|line| Release::parse(&line))
            .filter(|release| release.is_newer_than(env!("CARGO_PKG_VERSION")))
        else {
            return Ok(None);
        };
        writeln!(
            self.out,
            "Updating Plasma Extras to {}...",
            release.version()
        )?;
        // There it finds the add-ons beside it and doesn't download or update again
        let app = project.join("plasma-extras-app");
        if !self.fetch(&release.url(), &app)? || !works(&app, &release) {
            return failed("Couldn't update Plasma Extras itself. Continuing with this version.");
        }
        // Not possible for the installed copy, which `install_app` replaces with sudo
        let _ = replace_this_app(&app);
        Ok(Some(app))
    }

    fn run_app(&mut self, app: &Path, args: &[String]) -> Result<bool> {
        self.out.flush()?;
        let child = Command::new(app).args(args).spawn()?;
        let status = self.wait_for(child, true)?;
        match status.code() {
            Some(code @ 129..) => stopped_by(code - 128),
            Some(code) => Ok(code == 0),
            None => stopped_by(status.signal().unwrap_or_default()),
        }
    }

    fn run(&mut self, run: &Run) -> Result<bool> {
        self.out.flush()?;
        if let Some(signal) = self.signals.pending() {
            return stopped_by(signal);
        }
        self.terminal = None;
        let mut command = Command::new(run.program);
        command
            .args(&run.args)
            .envs(run.env.iter().map(|(name, value)| (name, value)));
        if let Some(dir) = &run.dir {
            command.current_dir(dir);
        }
        if run.input.is_some() {
            command.stdin(Stdio::piped());
        }
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(error) => {
                self.error(&format!("Couldn't start {}: {error}", run.program))?;
                return Ok(false);
            }
        };
        // Taking stdin closes it after writing, which tells the program that was all.
        // A program that stopped early makes this fail, but its exit status says why.
        // In a thread, because sudo doesn't read any of it until it has the password.
        if let (Some(input), Some(mut stdin)) = (run.input.clone(), child.stdin.take()) {
            thread::spawn(move || stdin.write_all(&input));
        }
        Ok(self.wait_for(child, false)?.success())
    }

    fn read_key(&mut self) -> Result<Key> {
        self.out.flush()?;
        let terminal = match self.terminal.take() {
            Some(terminal) => terminal,
            None => Terminal::open()?,
        };
        let key = self.terminal.insert(terminal).read_key(&self.signals)?;
        match key {
            Some(key) => Ok(key),
            None => stopped_by(self.signals.pending().unwrap_or(SIGHUP)),
        }
    }

    fn out(&mut self) -> &mut dyn Write {
        &mut self.out
    }

    fn error(&mut self, message: &str) -> io::Result<()> {
        self.out.flush()?;
        writeln!(io::stderr(), "{message}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sh(script: &str) -> Run {
        Run::new("sh", ["-c", script])
    }

    #[test]
    fn runs_programs() {
        let mut pc = System::new().unwrap();
        assert!(pc.run(&sh("exit 0")).unwrap());
        assert!(!pc.run(&sh("exit 3")).unwrap());
        // Ctrl+C has to reach this app too before it stops everything
        assert!(!pc.run(&sh("kill -INT $$")).unwrap());
        assert!(!pc.run(&Run::new("no-such-program-here", [""; 0])).unwrap());
    }

    #[test]
    fn a_program_gets_its_input_and_the_end_of_it() {
        let mut pc = System::new().unwrap();
        let mut run = sh(r#"test "$(cat)" = "two words""#);
        run.input = Some("two words\n".into());
        assert!(pc.run(&run).unwrap());
        // One that doesn't read it isn't a problem
        run = sh("exit 0");
        run.input = Some(vec![b'x'; 1_000_000]);
        assert!(pc.run(&run).unwrap());
    }
}
