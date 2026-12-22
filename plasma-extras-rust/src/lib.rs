//! Plasma Extras: installs, updates and removes the add-ons from
//! <https://github.com/SugarButterBuns/plasma-extras>

pub mod addon;
pub mod app;
pub mod cli;
pub mod cpu;
pub mod host;
mod install;
pub mod lockscreen;
pub mod menu;
pub mod picker;
pub mod rebuild;
pub mod style;
pub mod update;

// The real computer. Everything else also builds and is tested on Windows.
#[cfg(unix)]
mod signals;
#[cfg(unix)]
pub mod system;
#[cfg(unix)]
mod terminal;
