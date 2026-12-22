use std::process::ExitCode;

/// Returns instead of calling `process::exit`, which would skip deleting the download
#[cfg(unix)]
fn main() -> ExitCode {
    use std::{
        io::IsTerminal,
        path::{Path, PathBuf},
    };

    use plasma_extras::{app::App, host::Stop, lockscreen, rebuild, style::Style, system::System};

    let mut args = std::env::args_os();
    let name = args.next().map(PathBuf::from).unwrap_or_default();
    // Installed copies of this program do the jobs of these commands
    let called = |command| name.file_name() == Path::new(command).file_name();
    if called(lockscreen::COMMAND) {
        return patch_lock_screen();
    }
    let args: Vec<_> = args.map(|arg| arg.to_string_lossy().into_owned()).collect();
    let no_color = std::env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty());
    let style = Style::new(std::io::stdout().is_terminal(), no_color);

    let result = System::new().map_err(Stop::from).and_then(|mut host| {
        let mut app = App {
            host: &mut host,
            style,
        };
        if called(rebuild::COMMAND) {
            app.start_rebuild(&args)
        } else {
            app.start(&args)
        }
    });
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        // How shells report a program ended by a signal
        Err(Stop::Signal(signal)) => ExitCode::from(128 + signal),
        // The reader went away, as in `plasma-extras status | head -1`. Not a success, because
        // it can also cut an install short. 13 is the signal for this.
        Err(Stop::Io(error)) if error.kind() == std::io::ErrorKind::BrokenPipe => {
            ExitCode::from(128 + 13)
        }
        Err(Stop::Io(error)) => {
            show(&error);
            ExitCode::FAILURE
        }
        // `App::end` already turned these into `false`
        Err(Stop::Failed(_) | Stop::ProgramFailed) => ExitCode::FAILURE,
    }
}

#[cfg(unix)]
fn patch_lock_screen() -> ExitCode {
    use plasma_extras::lockscreen::Files;

    match Files::from_env().apply() {
        Ok(messages) => {
            for message in messages {
                show(&format!("lockscreen-noblur: {message}"));
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            show(&format!("lockscreen-noblur-apply: {message}"));
            ExitCode::FAILURE
        }
    }
}

/// `eprintln!` would panic if the window it writes to was closed
#[cfg(unix)]
fn show(message: &dyn std::fmt::Display) {
    use std::io::Write;

    let _ = writeln!(std::io::stderr(), "{message}");
}

#[cfg(not(unix))]
fn main() -> ExitCode {
    eprintln!("This only works on CachyOS, Arch and systems based on them.");
    ExitCode::FAILURE
}
