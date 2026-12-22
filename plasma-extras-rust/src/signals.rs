//! Notices signals, so the app can clean up before it stops. Without this, one would end
//! the program at once and leave the download and a changed terminal behind.

use std::{
    fs::File,
    io::{self, Read},
    os::unix::net::UnixStream,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    io::Errno,
};
use signal_hook::{
    consts::{SIGCHLD, SIGHUP, SIGINT, SIGQUIT, SIGTERM},
    flag,
    low_level::pipe,
};

pub struct Signals {
    /// The last signal that asked this program to stop, or 0
    last: Arc<AtomicUsize>,
    /// Gets a byte with every signal, which ends `wait`
    wake: UnixStream,
}

impl Signals {
    pub fn new() -> io::Result<Self> {
        let last = Arc::new(AtomicUsize::new(0));
        let (wake, sender) = UnixStream::pair()?;
        wake.set_nonblocking(true)?;
        for number in [SIGHUP, SIGINT, SIGQUIT, SIGTERM] {
            // Before the pipe, so `last` is already set when `wait` ends
            flag::register_usize(number, Arc::clone(&last), number.unsigned_abs() as usize)?;
            pipe::register(number, sender.try_clone()?)?;
        }
        // A program this one started has ended
        pipe::register(SIGCHLD, sender)?;
        Ok(Self { last, wake })
    }

    pub fn pending(&self) -> Option<i32> {
        match self.last.load(Ordering::Relaxed) {
            0 => None,
            number => i32::try_from(number).ok(),
        }
    }

    /// Forgets `signal`, but not a different one that came in since
    pub fn clear(&self, signal: i32) {
        let value = signal.unsigned_abs() as usize;
        let _ = self
            .last
            .compare_exchange(value, 0, Ordering::Relaxed, Ordering::Relaxed);
    }

    /// Sleeps until a signal, until `tty` has something to read (`true`), or the time is up
    pub fn wait(&self, tty: Option<&File>, milliseconds: i64) -> io::Result<bool> {
        let timeout = Timespec {
            tv_sec: milliseconds / 1000,
            tv_nsec: milliseconds % 1000 * 1_000_000,
        };
        let mut sources = vec![PollFd::new(&self.wake, PollFlags::IN)];
        sources.extend(tty.map(|tty| PollFd::new(tty, PollFlags::IN)));
        match poll(&mut sources, Some(&timeout)) {
            Ok(_) | Err(Errno::INTR) => {}
            Err(error) => return Err(error.into()),
        }
        let ready = sources.get(1).is_some_and(|tty| !tty.revents().is_empty());
        // Empties the pipe, or the next wait would end at once
        while (&self.wake).read(&mut [0; 64]).is_ok_and(|read| read > 0) {}
        Ok(ready)
    }
}
