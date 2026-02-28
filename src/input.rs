use std::cmp::min;
use std::io::{self, Write};
use std::path::Path;

use crate::ansi;
use crate::blob::{Blob, BlobAlloc, BlobSaveError};
use crate::common::{ChangeType, Mode, absdiff, is_printable_ascii, parse_u64_auto};
use crate::view::View;

fn short_file_name(filename: Option<&str>) -> String {
    filename
        .and_then(|name| Path::new(name).file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "[no name]".to_string())
}

fn quit_confirm_prompt(filename: Option<&str>) -> String {
    if filename.is_none() {
        return "Save changes before closing? (y,n,esc)".to_string();
    }

    let file_name = short_file_name(filename);
    format!("Save changes to {file_name} before closing? (y,n,esc)")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Ctrl(char),
    Esc,
    Insert,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum KeyBindings {
    #[default]
    Standard,
    Vim,
}

impl KeyBindings {
    pub fn from_name(name: &str) -> Option<Self> {
        if name.eq_ignore_ascii_case("standard") {
            return Some(Self::Standard);
        }
        if name.eq_ignore_ascii_case("vim") {
            return Some(Self::Vim);
        }
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CurMoveDirection {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputOutcome {
    Continue,
    Suspend,
}

#[derive(Clone, Debug)]
pub struct InputState {
    pub key_bindings: KeyBindings,
    pub mode: Mode,
    pub old_mode: Mode,
    pub mode_insert: bool,
    pub mode_ascii: bool,
    pub cur: usize,
    pub sel: usize,
    pub low_nibble: bool,
    pub cur_val: u8,
    pub search_len: usize,
    pub search_needle: Vec<u8>,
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
            search_len: 0,
            search_needle: Vec::new(),
        }
    }
}

include!("input/core.rs");
include!("input/command.rs");
include!("input/keymap.rs");
include!("input/parse.rs");
