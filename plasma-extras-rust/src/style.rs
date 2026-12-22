//! Terminal colors, or nothing when they shouldn't be used.

#[derive(Clone, Debug, Default)]
pub struct Style {
    pub bold: &'static str,
    pub dim: &'static str,
    pub blue: &'static str,
    pub green: &'static str,
    pub red: &'static str,
    pub off: &'static str,
}

impl Style {
    /// `no_color` is the NO_COLOR variable; an empty one counts as unset
    pub fn new(is_terminal: bool, no_color: bool) -> Self {
        if !is_terminal || no_color {
            return Self::default();
        }
        Self {
            bold: "\x1b[1m",
            dim: "\x1b[2m",
            blue: "\x1b[34m",
            green: "\x1b[32m",
            red: "\x1b[31m",
            off: "\x1b[0m",
        }
    }
}
