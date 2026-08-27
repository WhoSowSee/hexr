use std::cmp::min;
use std::io::{self, Write};
use std::path::Path;

use crate::ansi;
use crate::blob::{Blob, BlobSaveError};
use crate::common::{ChangeType, Mode, is_printable_ascii, parse_usize_auto};
use crate::editor::{InputOutcome, InputState, Key, KeyBindings};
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

enum CurMoveDirection {
    Left,
    Right,
}

include!("input/core.rs");
include!("input/actions.rs");
include!("input/navigation.rs");
include!("input/command.rs");
include!("input/keymap.rs");
include!("input/parse.rs");

#[cfg(test)]
#[path = "input/tests/mod.rs"]
mod tests;
