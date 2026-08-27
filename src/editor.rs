use crate::common::Mode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Key {
    Char(char),
    Ctrl(char),
    Esc,
    Delete,
    Up,
    Down,
    Right,
    Left,
    PgUp,
    PgDown,
    Home,
    End,
    Backspace,
    Enter,
    Tab,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum KeyBindings {
    #[default]
    Standard,
    Vim,
}

impl KeyBindings {
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        if name.eq_ignore_ascii_case("standard") {
            return Some(Self::Standard);
        }
        if name.eq_ignore_ascii_case("vim") {
            return Some(Self::Vim);
        }
        None
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum InputOutcome {
    Continue,
    Suspend,
}

pub(crate) struct InputState {
    pub(crate) key_bindings: KeyBindings,
    pub(crate) mode: Mode,
    pub(crate) old_mode: Mode,
    pub(crate) mode_insert: bool,
    pub(crate) mode_ascii: bool,
    pub(crate) cur: usize,
    pub(crate) sel: usize,
    pub(crate) low_nibble: bool,
    pub(crate) cur_val: u8,
    pub(crate) search_needle: Vec<u8>,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            key_bindings: KeyBindings::default(),
            mode: Mode::Input,
            old_mode: Mode::Input,
            mode_insert: false,
            mode_ascii: false,
            cur: 0,
            sel: 0,
            low_nibble: false,
            cur_val: 0,
            search_needle: Vec::new(),
        }
    }
}
