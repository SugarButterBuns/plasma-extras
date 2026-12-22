//! The menu that opens when no command is given.

use std::path::Path;

use crate::{
    addon::{AddOn, Status},
    app::{App, say},
    cli,
    cpu::Build,
    host::{Host, Result},
    picker::{Choice, Key, List, Ticks},
    style::Style,
};

impl<H: Host> App<'_, H> {
    fn cpu_lines(&self) -> String {
        let cpu = self.cpu();
        let mut lines = format!("  {:<14}{:.60}\n", "Your CPU", cpu.name());
        if self.host.machine().is_x86_64() {
            let Build { name, cpus } = cpu.best_build();
            lines += &format!(
                "  {:<14}{name} ({cpus}), picked automatically\n",
                "Best build"
            );
        }
        lines
    }

    pub(crate) fn menu(&mut self, project: &Path) -> Result<()> {
        #[derive(Clone, Copy)]
        enum Pick {
            Install,
            Update,
            Remove,
            Help,
            Quit,
        }

        // Running the detection takes a moment and its answer can't change
        let cpu = self.cpu_lines();
        let Style { bold, off, .. } = self.style;
        loop {
            write!(self.host.out(), "\x1b[H\x1b[2J")?;
            say!(
                self,
                "{bold}Plasma Extras{off} - login screen, lock screen and sound add-ons for KDE Plasma"
            );
            say!(self);
            say!(self, "{cpu}");

            let (mut have, mut new) = (Vec::new(), Vec::new());
            for addon in AddOn::ALL {
                let status = self.status(addon);
                say!(self, "  {:<14}{}", addon.name(), status.text(&self.style));
                if status.is_installed() {
                    have.push(addon);
                } else if status == Status::NotInstalled {
                    new.push(addon);
                }
            }
            say!(self);

            let mut picks = Vec::new();
            if !new.is_empty() {
                picks.push((Pick::Install, "Install add-ons"));
            }
            if !have.is_empty() {
                picks.push((Pick::Update, "Update or repair what I have"));
                picks.push((Pick::Remove, "Remove add-ons"));
            }
            picks.push((Pick::Help, "Help"));
            picks.push((Pick::Quit, "Quit"));

            let labels: Vec<_> = picks.iter().map(|(_, label)| *label).collect();
            let Some(at) = self.pick(
                "What would you like to do?",
                "(arrow keys, then Enter)",
                Choice::new(&labels),
            )?
            else {
                return Ok(());
            };
            say!(self);

            match picks[at].0 {
                Pick::Install => {
                    let ticked = self.tick("Which add-ons do you want?", &new)?;
                    if ticked.is_empty() {
                        continue;
                    }
                    self.install_all(&ticked, project)?;
                }
                Pick::Update => {
                    self.install_all(&have, project)?;
                }
                Pick::Remove => {
                    let ticked = self.tick(
                        "Which add-ons should be removed? KDE's own version comes back.",
                        &have,
                    )?;
                    if ticked.is_empty() {
                        continue;
                    }
                    self.remove_all(&ticked)?;
                }
                Pick::Help => write!(self.host.out(), "{}", cli::usage())?,
                Pick::Quit => return Ok(()),
            }
            self.pause("Press Enter to go back to the menu.")?;
        }
    }

    /// The ticked add-ons, or none for back
    fn tick(&mut self, question: &str, addons: &[AddOn]) -> Result<Vec<AddOn>> {
        self.pick(
            question,
            "Space ticks or unticks, Enter continues, Esc goes back",
            Ticks::new(addons),
        )
    }

    /// Shows a list under `question` until something is picked
    fn pick<L: List>(&mut self, question: &str, help: &str, mut list: L) -> Result<L::Picked> {
        let Style { bold, dim, off, .. } = self.style;
        say!(self, "{bold}{question}{off}{}{dim}{help}{off}", L::HELP_GAP);
        // No cursor, and no wrapping: going back up counts lines, so in a narrow window
        // a wrapped one would leave copies of the list behind
        write!(self.host.out(), "\x1b[?25l\x1b[?7l")?;
        let result = self.pick_with_keys(&mut list);
        // However that ended, the terminal has to work normally again
        let restored = write!(self.host.out(), "\x1b[?7h\x1b[?25h");
        let flushed = self.host.out().flush();
        let picked = result?;
        restored.and(flushed)?;
        Ok(picked)
    }

    fn pick_with_keys<L: List>(&mut self, list: &mut L) -> Result<L::Picked> {
        loop {
            list.draw(self.host.out(), &self.style)?;
            if let Some(picked) = list.press(self.host.read_key()?) {
                return Ok(picked);
            }
            write!(self.host.out(), "\x1b[{}A", list.height())?;
        }
    }

    pub(crate) fn pause(&mut self, message: &str) -> Result<()> {
        let Style { dim, off, .. } = self.style;
        say!(self);
        write!(self.host.out(), "{dim}{message}{off}")?;
        while self.host.read_key()? != Key::Enter {}
        say!(self);
        Ok(())
    }
}
