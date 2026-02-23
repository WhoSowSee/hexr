use std::cmp::min;
use std::io::{self, Write};

use crate::ansi;
use crate::blob::{Blob, BlobAlloc, BlobSaveError};
use crate::common::{ChangeType, Mode, absdiff, is_printable_ascii, parse_u64_auto};
use crate::view::View;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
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

impl InputState {
    fn reset_soft(&mut self) {
        self.low_nibble = false;
        self.cur_val = 0;
    }

    fn cur_bound(&self, blob: &Blob) -> usize {
        let mut bound = blob.len();
        if bound == 0 || (self.mode == Mode::Input && self.mode_insert) {
            bound += 1;
        }
        debug_assert!(bound >= 1);
        bound
    }

    fn sat_sub_step(x: usize, y: usize, z: usize, _: usize) -> usize {
        debug_assert!(z > 0);
        if x >= y * z { x - y * z } else { x % z }
    }

    fn sat_add_step(x: usize, y: usize, z: usize, bound: usize) -> usize {
        debug_assert!(z > 0);
        debug_assert!(x < bound);
        if x + y * z < bound {
            x + y * z
        } else {
            bound - 1 - (bound - 1 - x) % z
        }
    }

    fn cur_move_rel(
        &mut self,
        view: &mut View,
        blob: &Blob,
        dir: CurMoveDirection,
        off: usize,
        step: usize,
    ) {
        debug_assert!(self.cur <= self.cur_bound(blob));

        self.reset_soft();
        view.dirty_at(self.cur);
        self.cur = match dir {
            CurMoveDirection::Left => Self::sat_sub_step(self.cur, off, step, self.cur_bound(blob)),
            CurMoveDirection::Right => {
                Self::sat_add_step(self.cur, off, step, self.cur_bound(blob))
            }
        };
        debug_assert!(self.cur < self.cur_bound(blob));
        view.dirty_at(self.cur);
        view.adjust(blob, self);
    }

    fn cur_adjust(&mut self, view: &mut View, blob: &Blob) {
        self.reset_soft();
        let bound = self.cur_bound(blob);
        if self.cur >= bound {
            view.dirty_at(self.cur);
            self.cur = bound - 1;
            view.dirty_at(self.cur);
            view.adjust(blob, self);
        }
    }

    fn toggle_mode_select(&mut self, view: &mut View, blob: &Blob) {
        match self.mode {
            Mode::Input => {
                if blob.is_empty() {
                    return;
                }
                self.mode = Mode::Select;
                view.dirty_at(self.cur);
                if self.cur >= blob.len() {
                    self.cur -= 1;
                }
                self.sel = self.cur;
                view.dirty_at(self.cur);
            }
            Mode::Select => {
                self.mode = Mode::Input;
                view.dirty_from_to(self.sel, self.cur + 1);
                view.dirty_from_to(self.cur, self.sel + 1);
            }
            _ => unreachable!(),
        }
    }

    fn reset_hard(&mut self, view: &mut View, blob: &Blob) {
        if self.mode == Mode::Select {
            self.toggle_mode_select(view, blob);
        }
        self.mode_insert = false;
        self.mode_ascii = false;
        self.cur_adjust(view, blob);
        view.dirty_at(self.cur);
    }

    fn toggle_mode_insert(&mut self, view: &mut View, blob: &Blob) {
        if !blob.can_move() {
            view.error("can't insert: file is memory-mapped.");
            return;
        }
        if self.mode != Mode::Input {
            return;
        }
        self.mode_insert = !self.mode_insert;
        self.cur_adjust(view, blob);
        view.dirty_at(self.cur);
    }

    fn toggle_mode_ascii(&mut self, view: &mut View) {
        if self.mode != Mode::Input {
            return;
        }
        self.mode_ascii = !self.mode_ascii;
        view.dirty_at(self.cur);
    }

    fn do_yank(&mut self, view: &mut View, blob: &mut Blob) {
        match self.mode {
            Mode::Input => {
                self.sel = self.cur;
                self.mode = Mode::Select;
            }
            Mode::Select => {}
            _ => unreachable!(),
        }
        blob.yank(min(self.sel, self.cur), absdiff(self.sel, self.cur) + 1);
        self.toggle_mode_select(view, blob);
    }

    fn do_paste(&mut self, view: &mut View, blob: &mut Blob) -> usize {
        if self.mode != Mode::Input {
            return 0;
        }
        view.adjust(blob, self);
        self.reset_soft();
        let ty = if self.mode_insert {
            ChangeType::Insert
        } else {
            ChangeType::Replace
        };
        let retval = blob.paste(self.cur, ty);
        view.recompute(false, blob, self);
        if self.mode_insert {
            view.dirty_from(self.cur);
        } else {
            view.dirty_from_to(self.cur, self.cur + blob.clipboard.len());
        }
        retval
    }

    fn do_delete(&mut self, view: &mut View, blob: &mut Blob, back: bool) -> bool {
        if !blob.can_move() {
            view.error("can't delete: file is memory-mapped.");
            return false;
        }
        if blob.is_empty() {
            return false;
        }

        if back {
            if self.cur == 0 {
                return false;
            }
            self.cur_move_rel(view, blob, CurMoveDirection::Left, 1, 1);
            if !self.mode_insert {
                return true;
            }
        }

        match self.mode {
            Mode::Input => {
                if self.cur >= blob.len() {
                    self.toggle_mode_insert(view, blob);
                    return false;
                }
                self.mode = Mode::Select;
                self.cur_adjust(view, blob);
                self.sel = self.cur;
            }
            Mode::Select => {}
            _ => unreachable!(),
        }

        self.reset_soft();
        self.do_yank(view, blob);
        if self.cur > self.sel {
            std::mem::swap(&mut self.cur, &mut self.sel);
        }

        blob.delete(self.cur, self.sel - self.cur + 1, true);
        view.recompute(false, blob, self);
        self.cur_adjust(view, blob);
        view.dirty_from(self.cur);
        view.adjust(blob, self);
        true
    }

    fn do_quit(&self, view: &mut View, blob: &Blob, quit: &mut bool, force: bool) {
        if force || blob.is_saved() {
            *quit = true;
        } else {
            view.error("unsaved changes! use :q! if you are sure.");
        }
    }

    fn do_search_cont(&mut self, view: &mut View, blob: &Blob, dir: isize) {
        let blen = blob.len();
        if blen == 0 || self.search_len == 0 {
            return;
        }
        let cur = if dir > 0 {
            min(self.cur, blen - 1)
        } else {
            self.cur
        };
        let start = ((cur as isize + blen as isize + dir) % blen as isize) as usize;

        let Some(pos) = blob.search(&self.search_needle[..self.search_len], start, dir) else {
            return;
        };
        view.dirty_at(self.cur);
        self.cur = pos;
        view.dirty_at(self.cur);
        view.adjust(blob, self);
    }

    fn do_inc_dec(&mut self, view: &mut View, blob: &mut Blob, diff: u8) {
        if self.mode != Mode::Input || self.cur >= blob.len() {
            return;
        }
        let b = blob.at(self.cur).wrapping_add(diff);
        blob.replace(self.cur, &[b], true);
        view.dirty_at(self.cur);
    }

    fn do_home_end(&mut self, view: &mut View, blob: &Blob, soft: usize, hard: usize) {
        debug_assert!(soft <= self.cur_bound(blob));
        debug_assert!(hard <= self.cur_bound(blob));

        self.reset_soft();
        view.dirty_at(self.cur);
        self.cur = if self.cur == soft { hard } else { soft };
        view.dirty_at(self.cur);
        if self.mode == Mode::Select {
            view.dirty_from(0);
        }
        view.adjust(blob, self);
    }

    fn do_pgup_pgdown(
        &mut self,
        view: &mut View,
        blob: &Blob,
        f: fn(usize, usize, usize, usize) -> usize,
    ) {
        let prev_start = view.start;
        let prev_cur = self.cur;

        self.reset_soft();
        self.cur = f(self.cur, view.rows, view.cols, self.cur_bound(blob));
        view.start = f(view.start, view.rows, view.cols, self.cur_bound(blob));
        if prev_start != view.start {
            view.dirty_from(0);
        } else if prev_cur != self.cur {
            view.dirty_at(prev_cur);
            view.dirty_at(self.cur);
        }
        view.adjust(blob, self);
    }

    fn get_line<F>(
        &mut self,
        prefix: char,
        prompt_color: &str,
        normal_color: &str,
        read_key: &mut F,
    ) -> io::Result<Option<String>>
    where
        F: FnMut() -> io::Result<Option<Key>>,
    {
        print!(
            "{}{}{}{}{}",
            ansi::BOLD_ON,
            prompt_color,
            prefix,
            ansi::BOLD_OFF,
            normal_color
        );
        print!("{}", ansi::SHOW_CURSOR);
        io::stdout().flush()?;

        let mut out = String::new();
        loop {
            let Some(k) = read_key()? else {
                print!("{}", ansi::HIDE_CURSOR);
                io::stdout().flush()?;
                return Ok(None);
            };

            match k {
                Key::Esc => {
                    print!("{}", ansi::HIDE_CURSOR);
                    io::stdout().flush()?;
                    return Ok(None);
                }
                Key::Enter => {
                    print!("{}", ansi::HIDE_CURSOR);
                    io::stdout().flush()?;
                    return Ok(Some(out));
                }
                Key::Backspace => {
                    if out.is_empty() {
                        print!("{}", ansi::HIDE_CURSOR);
                        io::stdout().flush()?;
                        return Ok(None);
                    }
                    out.pop();
                    print!("\x08 \x08");
                    io::stdout().flush()?;
                }
                Key::Char(c) if is_printable_ascii(c) => {
                    out.push(c);
                    print!("{c}");
                    io::stdout().flush()?;
                }
                _ => {}
            }
        }
    }

    fn input_cmd(&mut self, view: &mut View, blob: &mut Blob, str_: &str, quit: &mut bool) {
        let line = str_.trim();
        if line.is_empty() {
            return;
        }

        let mut it = line.split_whitespace();
        let Some(cmd) = it.next() else {
            return;
        };

        if cmd == "w" || cmd == "wq" {
            let filename = it.next();
            match blob.save(filename) {
                Ok(()) => {
                    if cmd == "wq" {
                        self.do_quit(view, blob, quit, false);
                    }
                }
                Err(BlobSaveError::Filename) => view.error("can't save: no filename."),
                Err(BlobSaveError::Nonexistent) => view.error("can't save: nonexistent path."),
                Err(BlobSaveError::Permissions) => {
                    view.error("can't save: insufficient permissions.")
                }
                Err(BlobSaveError::Busy) => view.error("can't save: file is busy."),
                Err(BlobSaveError::Io) => view.error("can't save: unknown error"),
            }
            return;
        }

        if cmd == "q" || cmd == "q!" {
            self.do_quit(view, blob, quit, cmd == "q!");
            return;
        }

        if cmd == "colors" || cmd == "color" {
            if let Some(arg) = it.next() {
                view.color = matches!(arg.chars().next(), Some('1' | 'y' | 'Y'));
            }
            return;
        }

        if cmd == "columns" {
            if let Some(arg) = it.next() {
                if arg == "auto" {
                    view.set_cols(false, 0, blob, self);
                } else if let Some(n) = parse_u64_auto(arg) {
                    view.set_cols(false, n as isize, blob, self);
                }
            }
            return;
        }

        if cmd == "digits" {
            if let Some(arg) = it.next() {
                if arg == "auto" {
                    view.pos_digits = 4;
                } else if let Some(n) = parse_u64_auto(arg) {
                    view.pos_digits = n as usize;
                }
                view.recompute(true, blob, self);
            }
            return;
        }

        if let Some(n) = parse_u64_auto(cmd) {
            view.dirty_at(self.cur);
            if (n as usize) < self.cur_bound(blob) {
                self.cur = n as usize;
            }
            view.dirty_at(self.cur);
            view.adjust(blob, self);
        }
    }

    fn input_search(&mut self, view: &mut View, blob: &Blob, str_: &str) {
        self.search_len = 0;
        self.search_needle.clear();

        let line = str_.trim_start();
        if line.is_empty() {
            return;
        }

        let mut split = line.splitn(2, char::is_whitespace);
        let p = split.next().unwrap_or_default();
        let rest = split.next().unwrap_or("").trim_start();

        if p == "x" || p == "w" {
            let q = rest.split_whitespace().next().unwrap_or(p);
            let parsed = if p == "x" { unhex(q) } else { utf8_to_ucs2(q) };
            if let Some(bytes) = parsed {
                self.search_len = bytes.len();
                self.search_needle = bytes;
            }
        } else if p == "s" {
            let q = if rest.is_empty() { p } else { rest };
            self.search_needle = q.as_bytes().to_vec();
            self.search_len = self.search_needle.len();
        } else if let Some(bytes) = unhex(p) {
            self.search_len = bytes.len();
            self.search_needle = bytes;
        } else {
            self.search_needle = p.as_bytes().to_vec();
            self.search_len = self.search_needle.len();
        }

        self.do_search_cont(view, blob, 1);
    }

    pub fn get<F>(
        &mut self,
        blob: &mut Blob,
        view: &mut View,
        quit: &mut bool,
        read_key: &mut F,
    ) -> io::Result<InputOutcome>
    where
        F: FnMut() -> io::Result<Option<Key>>,
    {
        if matches!(self.mode, Mode::Command | Mode::Search) {
            ansi::cursor_line(view.rows - 1);
            print!("{}", ansi::CLEAR_LINE);

            let prefix = if self.mode == Mode::Command { ':' } else { '/' };
            if let Some(line) =
                self.get_line(prefix, view.theme.yellow, view.theme.normal, read_key)?
            {
                match self.mode {
                    Mode::Command => self.input_cmd(view, blob, &line, quit),
                    Mode::Search => self.input_search(view, blob, &line),
                    _ => unreachable!(),
                }
            }
            self.mode = self.old_mode;
            view.dirty_from(0);
            return Ok(InputOutcome::Continue);
        }

        debug_assert!(matches!(self.mode, Mode::Input | Mode::Select));

        let Some(k) = read_key()? else {
            return Ok(InputOutcome::Continue);
        };

        if self.mode == Mode::Input {
            if self.mode_ascii
                && let Key::Char(c) = k
                && is_printable_ascii(c)
            {
                if blob.is_empty() {
                    self.mode_insert = true;
                }

                let b = c as u8;
                if self.mode_insert {
                    blob.insert(self.cur, &[b], true);
                    view.recompute(false, blob, self);
                    view.dirty_from(self.cur);
                } else {
                    blob.replace(self.cur, &[b], true);
                    view.dirty_at(self.cur);
                }
                self.cur_move_rel(view, blob, CurMoveDirection::Right, 1, 1);
                return Ok(InputOutcome::Continue);
            }

            if let Key::Char(c @ ('0'..='9' | 'a'..='f')) = k {
                if blob.is_empty() {
                    self.mode_insert = true;
                }

                let nibble = if c <= '9' {
                    c as u8 - b'0'
                } else {
                    c as u8 - b'a' + 10
                };

                if self.mode_insert {
                    if !self.low_nibble {
                        self.cur_val = 0;
                    }
                    self.low_nibble = !self.low_nibble;
                    self.cur_val |= nibble << (4 * self.low_nibble as u8);
                    if self.low_nibble {
                        blob.insert(self.cur, &[self.cur_val], true);
                        view.recompute(false, blob, self);
                        view.dirty_from(self.cur);
                    } else {
                        blob.replace(self.cur, &[self.cur_val], true);
                        view.dirty_at(self.cur);
                        self.cur_move_rel(view, blob, CurMoveDirection::Right, 1, 1);
                        return Ok(InputOutcome::Continue);
                    }
                } else {
                    self.cur_val = if self.cur < blob.len() {
                        blob.at(self.cur)
                    } else {
                        0
                    };
                    self.cur_val &= 0x0f << (4 * self.low_nibble as u8);
                    self.low_nibble = !self.low_nibble;
                    self.cur_val |= nibble << (4 * self.low_nibble as u8);
                    blob.replace(self.cur, &[self.cur_val], true);
                    view.dirty_at(self.cur);
                    if !self.low_nibble {
                        self.cur_move_rel(view, blob, CurMoveDirection::Right, 1, 1);
                        return Ok(InputOutcome::Continue);
                    }
                }
                view.adjust(blob, self);
                return Ok(InputOutcome::Continue);
            }
        }

        match k {
            Key::Esc => self.reset_hard(view, blob),
            Key::Backspace => {
                self.do_delete(view, blob, true);
            }
            Key::Char('x') | Key::Delete => {
                self.do_delete(view, blob, false);
            }
            Key::Char('q') => self.do_quit(view, blob, quit, false),
            Key::Char('v') => self.toggle_mode_select(view, blob),
            Key::Char('y') => self.do_yank(view, blob),
            Key::Char('s') => {
                if self.mode == Mode::Select && self.cur > self.sel {
                    std::mem::swap(&mut self.sel, &mut self.cur);
                }
                if self.do_delete(view, blob, false) && !self.mode_insert {
                    self.toggle_mode_insert(view, blob);
                }
            }
            Key::Char('p') => {
                self.do_paste(view, blob);
            }
            Key::Char('P') => {
                let off = self.do_paste(view, blob);
                self.cur_move_rel(view, blob, CurMoveDirection::Right, off, 1);
            }
            Key::Char('i') => self.toggle_mode_insert(view, blob),
            Key::Tab => self.toggle_mode_ascii(view),
            Key::Char('u') => {
                if self.mode == Mode::Input
                    && let Some(pos) = blob.undo()
                {
                    self.cur = pos;
                    view.recompute(false, blob, self);
                    self.cur_adjust(view, blob);
                    view.adjust(blob, self);
                    view.dirty_from(0);
                }
            }
            Key::Ctrl('r') => {
                if self.mode == Mode::Input
                    && let Some(pos) = blob.redo()
                {
                    self.cur = pos;
                    view.recompute(false, blob, self);
                    self.cur_adjust(view, blob);
                    view.adjust(blob, self);
                    view.dirty_from(0);
                }
            }
            Key::Ctrl('g') => {
                let name = blob.filename.as_deref().unwrap_or("[no name]");
                let alloc = if blob.alloc == BlobAlloc::Mmap {
                    "[mmap]"
                } else {
                    ""
                };
                let saved = if blob.saved_dist != 0 {
                    "[modified]"
                } else {
                    "[saved]"
                };
                let percent = if blob.is_empty() {
                    100
                } else {
                    ((self.cur + 1) * 100) / blob.len()
                };
                let msg = format!(
                    "\"{name}\" {alloc}{saved} {}/{} bytes --{percent}%--",
                    self.cur,
                    blob.len()
                );
                view.message(&msg, None);
            }
            Key::Ctrl('l') => view.dirty_from(0),
            Key::Char(':') => {
                self.old_mode = self.mode;
                self.mode = Mode::Command;
            }
            Key::Char('/') => {
                self.old_mode = self.mode;
                self.mode = Mode::Search;
            }
            Key::Char('n') => self.do_search_cont(view, blob, 1),
            Key::Char('N') => self.do_search_cont(view, blob, -1),
            Key::Ctrl('a') => self.do_inc_dec(view, blob, 1),
            Key::Ctrl('x') => self.do_inc_dec(view, blob, 0xff),
            Key::Char('j') | Key::Down => {
                self.cur_move_rel(view, blob, CurMoveDirection::Right, 1, view.cols);
            }
            Key::Char('k') | Key::Up => {
                self.cur_move_rel(view, blob, CurMoveDirection::Left, 1, view.cols);
            }
            Key::Char('l') | Key::Right => {
                self.cur_move_rel(view, blob, CurMoveDirection::Right, 1, 1);
            }
            Key::Char('h') | Key::Left => {
                self.cur_move_rel(view, blob, CurMoveDirection::Left, 1, 1);
            }
            Key::Char('^') => {
                let off = (self.cur - view.start) % view.cols;
                self.cur_move_rel(view, blob, CurMoveDirection::Left, off, 1);
            }
            Key::Char('$') => {
                let off = view.cols - 1 - (self.cur - view.start) % view.cols;
                self.cur_move_rel(view, blob, CurMoveDirection::Right, off, 1);
            }
            Key::Char('g') | Key::Home => {
                self.do_home_end(view, blob, min(view.start, self.cur_bound(blob) - 1), 0);
            }
            Key::Char('G') | Key::End => {
                let soft = min(
                    view.start + view.rows * view.cols - 1,
                    self.cur_bound(blob) - 1,
                );
                self.do_home_end(view, blob, soft, self.cur_bound(blob) - 1);
            }
            Key::Ctrl('u') | Key::PgUp => {
                self.do_pgup_pgdown(view, blob, Self::sat_sub_step);
            }
            Key::Ctrl('d') | Key::PgDown => {
                self.do_pgup_pgdown(view, blob, Self::sat_add_step);
            }
            Key::Char('[') => {
                view.set_cols(true, -1, blob, self);
            }
            Key::Char(']') => {
                view.set_cols(true, 1, blob, self);
            }
            Key::Ctrl('z') => return Ok(InputOutcome::Suspend),
            _ => {}
        }

        Ok(InputOutcome::Continue)
    }
}

fn unhex_digit(c: char) -> Option<u8> {
    match c {
        '0'..='9' => Some(c as u8 - b'0'),
        'a'..='f' => Some(c as u8 - b'a' + 10),
        'A'..='F' => Some(c as u8 - b'A' + 10),
        _ => None,
    }
}

fn unhex(hex: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(hex.len() / 2);
    let mut chars = hex.chars().peekable();
    while chars.peek().is_some() {
        while matches!(chars.peek(), Some(c) if c.is_ascii_whitespace()) {
            chars.next();
        }
        if chars.peek().is_none() {
            break;
        }
        let hi = chars.next().and_then(unhex_digit)?;
        let lo = chars.next().and_then(unhex_digit)?;
        out.push((hi << 4) | lo);
    }
    Some(out)
}

fn utf8_to_ucs2(str_: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(str_.len() * 2);
    for c in str_.chars() {
        let code = c as u32;
        if code > 0xffff {
            return None;
        }
        out.push((code & 0xff) as u8);
        out.push((code >> 8) as u8);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unhex_parses_with_spaces() {
        assert_eq!(unhex("41 42 43"), Some(vec![0x41, 0x42, 0x43]));
        assert_eq!(unhex("0a0B"), Some(vec![0x0a, 0x0b]));
    }

    #[test]
    fn utf8_to_ucs2_little_endian() {
        assert_eq!(utf8_to_ucs2("A"), Some(vec![0x41, 0x00]));
        assert_eq!(utf8_to_ucs2("Ж"), Some(vec![0x16, 0x04]));
    }

    #[test]
    fn parse_number_like_strtoull_base0() {
        assert_eq!(parse_u64_auto("42"), Some(42));
        assert_eq!(parse_u64_auto("052"), Some(42));
        assert_eq!(parse_u64_auto("0x2a"), Some(42));
    }
}
