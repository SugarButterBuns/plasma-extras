//! The arrow-key lists: what each key does, and how the lists are drawn.

use std::io::{self, Write};

use crate::{addon::AddOn, style::Style};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Space,
    Enter,
    Back,
    Other,
}

impl Key {
    /// What a key sends: its first byte, and for Esc the two bytes that may follow at once
    pub fn from_bytes(first: u8, rest: &[u8]) -> Self {
        match (first, rest) {
            (b'\n' | b'\r', _) => Self::Enter,
            (b' ', _) => Self::Space,
            (b'k', _) | (0x1b, b"[A" | b"OA") => Self::Up,
            (b'j', _) | (0x1b, b"[B" | b"OB") => Self::Down,
            (b'q', _) | (0x1b, []) => Self::Back,
            _ => Self::Other,
        }
    }
}

/// A list on screen that keys move through
pub trait List {
    type Picked;
    /// Between the question and its help
    const HELP_GAP: &str;

    /// How many lines `draw` writes
    fn height(&self) -> usize;
    fn draw(&self, out: &mut dyn Write, style: &Style) -> io::Result<()>;
    /// What was picked, once something is
    fn press(&mut self, key: Key) -> Option<Self::Picked>;
}

fn moved(at: usize, len: usize, key: Key) -> usize {
    match key {
        Key::Up => (at + len - 1) % len,
        Key::Down => (at + 1) % len,
        _ => at,
    }
}

/// Pick one line
pub struct Choice<'a> {
    options: &'a [&'a str],
    at: usize,
}

impl<'a> Choice<'a> {
    pub fn new(options: &'a [&'a str]) -> Self {
        Self { options, at: 0 }
    }
}

impl List for Choice<'_> {
    /// The option's number, or `None` for back
    type Picked = Option<usize>;
    const HELP_GAP: &str = " ";

    fn height(&self) -> usize {
        self.options.len()
    }

    fn press(&mut self, key: Key) -> Option<Option<usize>> {
        match key {
            Key::Enter => return Some(Some(self.at)),
            Key::Back => return Some(None),
            _ => self.at = moved(self.at, self.options.len(), key),
        }
        None
    }

    fn draw(&self, out: &mut dyn Write, style: &Style) -> io::Result<()> {
        for (i, option) in self.options.iter().enumerate() {
            if i == self.at {
                let Style {
                    blue, bold, off, ..
                } = style;
                writeln!(out, "\x1b[K{blue}{bold}> {option}{off}")?;
            } else {
                writeln!(out, "\x1b[K  {option}")?;
            }
        }
        Ok(())
    }
}

/// Tick any number of add-ons
pub struct Ticks {
    lines: Vec<(AddOn, bool)>,
    at: usize,
    hint: &'static str,
}

impl Ticks {
    /// A single add-on starts ticked, since there's nothing to choose between
    pub fn new(addons: &[AddOn]) -> Self {
        let only_one = addons.len() == 1;
        Self {
            lines: addons.iter().map(|addon| (*addon, only_one)).collect(),
            at: 0,
            hint: "",
        }
    }
}

impl List for Ticks {
    /// None means back
    type Picked = Vec<AddOn>;
    const HELP_GAP: &str = "\n";

    fn height(&self) -> usize {
        self.lines.len() + 1
    }

    fn press(&mut self, key: Key) -> Option<Vec<AddOn>> {
        self.hint = "";
        match key {
            Key::Back => return Some(Vec::new()),
            Key::Space => {
                if let Some((_, ticked)) = self.lines.get_mut(self.at) {
                    *ticked = !*ticked;
                }
            }
            Key::Enter => {
                let ticked: Vec<_> = self
                    .lines
                    .iter()
                    .filter_map(|(addon, ticked)| ticked.then_some(*addon))
                    .collect();
                if !ticked.is_empty() {
                    return Some(ticked);
                }
                self.hint = "Nothing is ticked yet. Press Space to tick the marked line.";
            }
            _ => self.at = moved(self.at, self.lines.len(), key),
        }
        None
    }

    fn draw(&self, out: &mut dyn Write, style: &Style) -> io::Result<()> {
        let Style {
            blue,
            bold,
            dim,
            off,
            ..
        } = style;
        for (i, (addon, ticked)) in self.lines.iter().enumerate() {
            let mark = if *ticked { 'x' } else { ' ' };
            let name = addon.name();
            if i == self.at {
                write!(out, "\x1b[K{blue}{bold}> [{mark}] {name}{off}")?;
            } else {
                write!(out, "\x1b[K  [{mark}] {name}")?;
            }
            writeln!(out, " {dim}- {}{off}", addon.about())?;
        }
        writeln!(out, "\x1b[K{}", self.hint)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys() {
        assert_eq!(Key::from_bytes(0x1b, b"[A"), Key::Up);
        assert_eq!(Key::from_bytes(0x1b, b"OB"), Key::Down);
        assert_eq!(Key::from_bytes(0x1b, b""), Key::Back);
        assert_eq!(Key::from_bytes(0x1b, b"[D"), Key::Other);
        assert_eq!(Key::from_bytes(0x1b, b"["), Key::Other);
        assert_eq!(Key::from_bytes(b'\n', b""), Key::Enter);
        assert_eq!(Key::from_bytes(b'j', b""), Key::Down);
        assert_eq!(Key::from_bytes(b'x', b""), Key::Other);
    }

    /// Going back up relies on this
    #[test]
    fn height_is_the_number_of_lines_drawn() {
        fn lines(list: &impl List) -> usize {
            let mut out = Vec::new();
            list.draw(&mut out, &Style::default()).unwrap();
            out.iter().filter(|byte| **byte == b'\n').count()
        }
        let choice = Choice::new(&["a", "b"]);
        assert_eq!(lines(&choice), choice.height());
        let mut ticks = Ticks::new(&AddOn::ALL);
        ticks.press(Key::Enter);
        assert_eq!(lines(&ticks), ticks.height());
    }

    #[test]
    fn choice_wraps_both_ways() {
        let mut choice = Choice::new(&["a", "b", "c"]);
        assert_eq!(choice.press(Key::Up), None);
        assert_eq!(choice.at, 2);
        assert_eq!(choice.press(Key::Down), None);
        assert_eq!(choice.at, 0);
        choice.press(Key::Down);
        choice.press(Key::Space);
        choice.press(Key::Other);
        assert_eq!(choice.press(Key::Enter), Some(Some(1)));
        assert_eq!(choice.press(Key::Back), Some(None));
    }

    #[test]
    fn enter_needs_a_tick() {
        let mut ticks = Ticks::new(&AddOn::ALL);
        assert_eq!(ticks.press(Key::Enter), None);
        assert!(ticks.hint.starts_with("Nothing is ticked"));
        ticks.press(Key::Down);
        assert_eq!(ticks.hint, "");
        ticks.press(Key::Space);
        assert_eq!(ticks.press(Key::Enter), Some(vec![AddOn::LockScreen]));
    }

    #[test]
    fn ticks_keep_list_order_and_can_be_undone() {
        let mut ticks = Ticks::new(&AddOn::ALL);
        for key in [
            Key::Up,
            Key::Space,
            Key::Down,
            Key::Space,
            Key::Down,
            Key::Space,
            Key::Space,
        ] {
            assert_eq!(ticks.press(key), None);
        }
        assert_eq!(
            ticks.press(Key::Enter),
            Some(vec![AddOn::LoginScreen, AddOn::SoundFormat])
        );
        assert_eq!(ticks.press(Key::Back), Some(vec![]));
    }

    #[test]
    fn only_one_starts_ticked() {
        let mut ticks = Ticks::new(&[AddOn::SoundFormat]);
        assert_eq!(ticks.press(Key::Enter), Some(vec![AddOn::SoundFormat]));
    }
}
