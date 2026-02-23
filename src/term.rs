use std::env;
use std::io::{self, Write};

use crossterm::terminal::{disable_raw_mode, enable_raw_mode, size};

use crate::ansi;

#[derive(Clone, Debug, Default)]
pub struct TermState {
    pub initialized: bool,
    pub is_basic: bool,
}

impl TermState {
    pub fn init(&mut self) {
        self.is_basic = env::var("TERM").is_ok_and(|name| name == "Linux");
        self.initialized = true;
    }

    pub fn text(&self, leave_alternate: bool) -> io::Result<()> {
        if !self.initialized {
            return Ok(());
        }
        if leave_alternate {
            print!("{}", ansi::LEAVE_ALTERNATE_SCREEN);
        }
        ansi::cursor_column(0);
        print!("{}", ansi::CLEAR_LINE);
        print!("{}", ansi::SHOW_CURSOR);
        io::stdout().flush()?;
        disable_raw_mode()
    }

    pub fn visual(&self) -> io::Result<()> {
        enable_raw_mode()?;
        print!("{}", ansi::ENTER_ALTERNATE_SCREEN);
        print!("{}", ansi::HIDE_CURSOR);
        io::stdout().flush()
    }

    pub fn size(&self) -> io::Result<(usize, usize)> {
        let (w, h) = size()?;
        Ok((w as usize, h as usize))
    }
}
