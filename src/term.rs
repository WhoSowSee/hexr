use std::env;
use std::io::{self, Write};

use crossterm::terminal::{disable_raw_mode, enable_raw_mode, size};

use crate::ansi;

pub(crate) fn is_basic() -> bool {
    env::var("TERM").is_ok_and(|name| name == "Linux")
}

pub(crate) fn text() -> io::Result<()> {
    print!("{}", ansi::LEAVE_ALTERNATE_SCREEN);
    ansi::cursor_column(0);
    print!("{}", ansi::CLEAR_LINE);
    print!("{}", ansi::SHOW_CURSOR);
    io::stdout().flush()?;
    disable_raw_mode()
}

pub(crate) fn visual() -> io::Result<()> {
    enable_raw_mode()?;
    print!("{}", ansi::ENTER_ALTERNATE_SCREEN);
    print!("{}", ansi::HIDE_CURSOR);
    io::stdout().flush()
}

pub(crate) fn dimensions() -> io::Result<(usize, usize)> {
    let (width, height) = size()?;
    Ok((usize::from(width), usize::from(height)))
}
