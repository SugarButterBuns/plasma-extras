//! Everything the app needs from the computer, so the tests can swap in a made-up one.

use std::{
    ffi::{OsStr, OsString},
    fmt, io,
    path::{Path, PathBuf},
};

use tempfile::TempDir;

use crate::{addon::Machine, picker::Key};

/// Why the app stops early
#[derive(Debug)]
pub enum Stop {
    /// Something the user should read
    Failed(String),
    /// A program failed, and showed the reason itself
    ProgramFailed,
    /// The number of the signal that asked the app to stop, such as 2 for Ctrl+C
    Signal(u8),
    Io(io::Error),
}

impl Stop {
    /// For `map_err`: something went wrong with the file at `path`
    pub fn at(path: &Path) -> impl FnOnce(io::Error) -> Self {
        move |error| Self::Failed(format!("{}: {error}", path.display()))
    }
}

impl From<io::Error> for Stop {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

pub type Result<T> = std::result::Result<T, Stop>;

pub fn failed<T>(message: impl Into<String>) -> Result<T> {
    Err(Stop::Failed(message.into()))
}

/// A program to run, with its arguments kept apart so nothing needs quoting
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub program: &'static str,
    pub args: Vec<OsString>,
    /// Sent to the program's input instead of the keyboard's
    pub input: Option<Vec<u8>>,
    /// The folder to run it in, if that matters
    pub dir: Option<PathBuf>,
    pub env: Vec<(&'static str, OsString)>,
}

impl Run {
    pub fn new<A: AsRef<OsStr>>(program: &'static str, args: impl IntoIterator<Item = A>) -> Self {
        Self {
            program,
            args: Vec::new(),
            input: None,
            dir: None,
            env: Vec::new(),
        }
        .args(args)
    }

    pub fn args<A: AsRef<OsStr>>(mut self, args: impl IntoIterator<Item = A>) -> Self {
        let args = args.into_iter().map(|arg| arg.as_ref().to_owned());
        self.args.extend(args);
        self
    }

    pub fn arg(self, arg: impl AsRef<OsStr>) -> Self {
        self.args([arg])
    }
}

/// A command run as root
pub fn sudo<A: AsRef<OsStr>>(args: impl IntoIterator<Item = A>) -> Run {
    Run::new("sudo", args)
}

impl fmt::Display for Run {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.program)?;
        for arg in &self.args {
            write!(f, " {}", arg.display())?;
        }
        Ok(())
    }
}

pub trait Host {
    // Facts about the computer
    fn has_terminal(&self) -> bool;
    fn is_root(&self) -> bool;
    fn machine(&self) -> Machine;
    fn exists(&self, path: &str) -> bool;
    /// The contents of this program's file
    fn this_app(&self) -> io::Result<Vec<u8>>;
    /// The contents of a text file, or `None` if there isn't one
    fn file(&self, path: &str) -> Option<String>;
    /// What a program prints, in English. Empty if it can't be started.
    fn output(&self, run: &Run) -> String;
    /// One of the user's own folders: from `variable`, or `default` in their home
    fn user_folder(&self, variable: &str, default: &str) -> PathBuf;

    // Things it does
    /// A new folder for building, on disk because a build can be large. It's deleted with
    /// the returned value.
    fn temp_folder(&mut self) -> Result<TempDir>;
    /// The folder with the add-ons: next to this program, or freshly downloaded
    fn project(&mut self) -> Result<PathBuf>;
    /// Downloads a newer version of this app, if there is one. Fails if it doesn't work here.
    fn newer_app(&mut self, project: &Path) -> Result<Option<PathBuf>>;
    /// Lets another version of this app do everything, and ends the way it did
    fn run_app(&mut self, app: &Path, args: &[String]) -> Result<bool>;
    /// Runs a program to its end. `false` if it failed or couldn't be started.
    fn run(&mut self, run: &Run) -> Result<bool>;
    fn read_key(&mut self) -> Result<Key>;
    fn out(&mut self) -> &mut dyn io::Write;
    fn error(&mut self, message: &str) -> io::Result<()>;
}
