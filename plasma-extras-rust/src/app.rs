//! What each command does. The menu is in `menu.rs`.

use std::path::{Path, PathBuf};

use crate::{
    addon::{AddOn, Status, Task},
    cli::{self, Action},
    host::{Host, Result, Stop, failed, sudo},
    rebuild,
    style::Style,
};

pub const APP: &str = "/usr/local/bin/plasma-extras";
pub const MENU_ENTRY: &str = "/usr/local/share/applications/plasma-extras.desktop";

pub struct App<'a, H> {
    pub host: &'a mut H,
    pub style: Style,
}

macro_rules! say {
    ($app:expr) => { writeln!($app.host.out())? };
    ($app:expr, $($text:tt)*) => { writeln!($app.host.out(), $($text)*)? };
}
pub(crate) use say;

impl<H: Host> App<'_, H> {
    /// Does what the command line asks, and says whether it worked
    pub fn start(&mut self, args: &[String]) -> Result<bool> {
        let action = cli::parse(args);
        let in_menu = action == Ok(Action::Menu);
        let result = action
            .map_err(Stop::Failed)
            .and_then(|action| self.act(action, args));
        self.end(result, in_menu)
    }

    /// Shows what went wrong, and makes sure everything is on screen
    pub(crate) fn end(&mut self, result: Result<bool>, in_menu: bool) -> Result<bool> {
        let unread = in_menu && matches!(result, Err(Stop::Failed(_)));
        let result = self.worked(result);
        // Opened from the application menu, the window would close before this can be read
        if unread {
            self.pause("Press Enter to close.")?;
        }
        let flushed = self.host.out().flush();
        let worked = result?;
        flushed?;
        Ok(worked)
    }

    /// Shows a failure and turns it into `false`. Other reasons to stop are passed on.
    fn worked(&mut self, result: Result<bool>) -> Result<bool> {
        match result {
            Err(Stop::ProgramFailed) => Ok(false),
            Err(Stop::Failed(message)) => {
                let Style { red, off, .. } = self.style;
                self.host.error(&format!("{red}{message}{off}"))?;
                Ok(false)
            }
            result => result,
        }
    }

    fn act(&mut self, action: Action, args: &[String]) -> Result<bool> {
        if action == Action::Help || (action == Action::Menu && !self.host.has_terminal()) {
            write!(self.host.out(), "{}", cli::usage())?;
            return Ok(action == Action::Help);
        }
        if self.host.is_root() {
            return failed("Run this as your normal user, without sudo.");
        }
        if !self.host.exists("/usr/bin/pacman") {
            return failed("This only works on CachyOS, Arch and systems based on them.");
        }
        if action == Action::Menu {
            let project = self.host.project()?;
            return match self.newer_app(&project, true)? {
                Some(app) => self.host.run_app(&app, args),
                None => self.menu(&project).map(|()| true),
            };
        }
        if action == Action::Status {
            for addon in AddOn::ALL {
                let status = self.status(addon).text(&self.style);
                say!(self, "{:<14}{status}", addon.name());
            }
            return Ok(true);
        }

        // Refusing comes before the download, so it doesn't make anyone wait
        let addons = match action {
            Action::Update => {
                let addons: Vec<_> = self.installed().collect();
                if addons.is_empty() {
                    return failed("No add-ons are installed yet.");
                }
                addons
            }
            Action::Install(addons) => {
                for addon in &addons {
                    if let Status::Blocked(why) = self.status(*addon) {
                        return failed(format!("{} can't be installed: {why}.", addon.name()));
                    }
                }
                addons
            }
            Action::Remove(addons) => {
                for addon in &addons {
                    if !self.is_installed(*addon) {
                        return failed(format!("{} isn't installed.", addon.name()));
                    }
                }
                // Needs nothing from the download
                return self.remove_all(&addons);
            }
            Action::Menu | Action::Help | Action::Status => return Ok(true), // Done above
        };
        let project = self.host.project()?;
        match self.newer_app(&project, false)? {
            Some(app) => self.host.run_app(&app, args),
            None => self.install_all(&addons, &project),
        }
    }

    /// A newer version of this app to use instead. If updating fails, this one carries on.
    fn newer_app(&mut self, project: &Path, in_menu: bool) -> Result<Option<PathBuf>> {
        match self.host.newer_app(project) {
            Err(Stop::Failed(message)) => {
                self.host.error(&message)?;
                // The menu clears the screen
                if in_menu {
                    self.pause("Press Enter to continue.")?;
                }
                Ok(None)
            }
            result => result,
        }
    }

    pub(crate) fn status(&self, addon: AddOn) -> Status {
        if !self.is_installed(addon) {
            match self.host.machine().blocked(addon) {
                Some(why) => Status::Blocked(why),
                None => Status::NotInstalled,
            }
        } else if addon == AddOn::LoginScreen && !self.host.exists(rebuild::ACTIVE) {
            Status::NotActive
        } else {
            Status::Installed
        }
    }

    /// Also updates them. One that fails doesn't stop the others.
    pub(crate) fn install_all(&mut self, addons: &[AddOn], project: &Path) -> Result<bool> {
        let (done, not_done) = self.each(addons, |app, addon| app.install(addon, project))?;
        if !done.is_empty() {
            let result = self.install_app().map(|()| true);
            if !self.worked(result)? {
                say!(self, "Couldn't add Plasma Extras to the application menu.");
            }
        }
        self.summary(Task::Install, &done, &not_done)?;
        Ok(not_done.is_empty())
    }

    pub(crate) fn remove_all(&mut self, addons: &[AddOn]) -> Result<bool> {
        let (done, not_done) = self.each(addons, Self::remove)?;
        self.summary(Task::Remove, &done, &not_done)?;
        self.remove_unneeded_app()?;
        Ok(not_done.is_empty())
    }

    /// Does `job` for each add-on, and returns the ones it worked for and the others
    fn each(
        &mut self,
        addons: &[AddOn],
        job: impl Fn(&mut Self, AddOn) -> Result<()>,
    ) -> Result<(Vec<AddOn>, Vec<AddOn>)> {
        let Style { bold, off, .. } = self.style;
        say!(self);
        say!(self, "This can take several minutes.");
        say!(
            self,
            "- If it asks for a password, type yours and press Enter. Nothing shows while you type."
        );
        say!(self, "- If it asks to proceed, press Enter.");

        let (mut done, mut not_done) = (Vec::new(), Vec::new());
        for &addon in addons {
            say!(self);
            say!(self, "{bold}=== {} ==={off}", addon.name());
            let result = job(self, addon).map(|()| true);
            if self.worked(result)? {
                done.push(addon);
            } else {
                not_done.push(addon);
            }
        }
        Ok((done, not_done))
    }

    fn summary(&mut self, task: Task, done: &[AddOn], not_done: &[AddOn]) -> Result<()> {
        let Style {
            bold,
            green,
            red,
            off,
            ..
        } = self.style;
        say!(self);
        say!(self, "{bold}=== Finished ==={off}");
        for addon in done {
            match task {
                Task::Install => say!(
                    self,
                    "{green}Installed{off} {}: {}",
                    addon.name(),
                    addon.next_step()
                ),
                Task::Remove => say!(self, "{green}Removed{off} {}", addon.name()),
            }
        }
        for addon in not_done {
            say!(
                self,
                "{red}Failed{off} {}: the reason is in the messages above.",
                addon.name()
            );
        }
        if task == Task::Install && !done.is_empty() {
            say!(self);
            say!(
                self,
                "To update or remove add-ons later, open Plasma Extras from the application menu."
            );
        }
        if task == Task::Install && !not_done.is_empty() {
            say!(self);
            say!(
                self,
                "Updating your system often fixes a failed install. Run this, restart, and try again:"
            );
            say!(self, "  sudo pacman -Syu");
        }
        Ok(())
    }

    /// Without add-ons there's nothing left for the app to manage
    fn remove_unneeded_app(&mut self) -> Result<()> {
        if !self.host.exists(APP) || self.installed().next().is_some() {
            return Ok(());
        }
        if self.host.run(&sudo(["rm", "-f", APP, MENU_ENTRY]))? {
            say!(
                self,
                "No add-ons are left, so Plasma Extras was removed from the application menu too."
            );
        }
        Ok(())
    }

    fn installed(&self) -> impl Iterator<Item = AddOn> + '_ {
        AddOn::ALL
            .into_iter()
            .filter(|addon| self.is_installed(*addon))
    }
}

#[cfg(test)]
#[path = "app_tests.rs"]
mod tests;
