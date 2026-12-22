//! Reads single key presses from the terminal.

use std::{fs::File, io};

use rustix::{
    io::Errno,
    termios::{LocalModes, OptionalActions, SpecialCodeIndex, Termios, tcgetattr, tcsetattr},
};

use crate::{picker::Key, signals::Signals};

/// While this exists, keys arrive at once and aren't shown. Dropping it undoes that.
pub struct Terminal {
    tty: File,
    normal: Termios,
}

impl Terminal {
    pub fn open() -> io::Result<Self> {
        let tty = File::open("/dev/tty")?;
        let normal = tcgetattr(&tty)?;
        let mut raw = normal.clone();
        // Ctrl+C still sends its signal
        raw.local_modes
            .remove(LocalModes::ICANON | LocalModes::ECHO);
        raw.special_codes[SpecialCodeIndex::VMIN] = 1;
        raw.special_codes[SpecialCodeIndex::VTIME] = 0;
        // Turns Ctrl+Z off: coming back with `fg`, the shell has undone all this and the
        // menu would ignore every key
        raw.special_codes[SpecialCodeIndex::VSUSP] = 0;
        tcsetattr(&tty, OptionalActions::Now, &raw)?;
        Ok(Self { tty, normal })
    }

    /// `None` when the terminal is gone or a signal asked to stop
    pub fn read_key(&self, signals: &Signals) -> io::Result<Option<Key>> {
        loop {
            if signals.pending().is_some() {
                return Ok(None);
            }
            if signals.wait(Some(&self.tty), 1000)? {
                break;
            }
        }
        let Some(first) = self.read_byte()? else {
            return Ok(None);
        };
        // An arrow key sends Esc and two more bytes; the Esc key sends nothing more
        let mut rest = Vec::new();
        while first == 0x1b && rest.len() < 2 && signals.wait(Some(&self.tty), 100)? {
            let Some(byte) = self.read_byte()? else {
                break;
            };
            rest.push(byte);
        }
        Ok(Some(Key::from_bytes(first, &rest)))
    }

    /// One byte at a time, so keys typed ahead stay there for sudo or pacman to read
    fn read_byte(&self) -> io::Result<Option<u8>> {
        let mut byte = [0];
        match rustix::io::retry_on_intr(|| rustix::io::read(&self.tty, &mut byte)) {
            Ok(0) | Err(Errno::IO) => Ok(None), // The window was closed
            Ok(_) => Ok(Some(byte[0])),
            Err(error) => Err(error.into()),
        }
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        // Fails when the terminal is gone, and then there's nothing to put back
        let _ = tcsetattr(&self.tty, OptionalActions::Now, &self.normal);
    }
}
