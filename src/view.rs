use std::cmp::{max, min};
use std::io::{self, Write};

use crate::ansi;
use crate::blob::Blob;
use crate::common::{CONFIG_ROUND_COLS, Mode, bit_length};
use crate::input::InputState;
use crate::theme::Theme;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewStyle {
    #[default]
    Pretty,
    Simple,
}

impl ViewStyle {
    pub fn from_name(name: &str) -> Option<Self> {
        if name.eq_ignore_ascii_case("pretty") {
            Some(Self::Pretty)
        } else if name.eq_ignore_ascii_case("simple") {
            Some(Self::Simple)
        } else {
            None
        }
    }

    pub fn available_names() -> &'static [&'static str] {
        &["pretty", "simple"]
    }
}

const BOX_VERTICAL: char = '│';
const BOX_HORIZONTAL: char = '─';
const BOX_TOP_LEFT: char = '╭';
const BOX_BOTTOM_LEFT: char = '╰';
const BOX_TOP_RIGHT: char = '╮';
const BOX_BOTTOM_RIGHT: char = '╯';
const BOX_TOP_JOIN: char = '┬';
const BOX_BOTTOM_JOIN: char = '┴';
const LEFT_BORDER_WIDTH: usize = 1;
const OFFSET_SUFFIX_WIDTH: usize = 2;
const ASCII_BORDERS_WIDTH: usize = 2;
const FRAME_LINES: usize = 2;

#[derive(Clone, Debug)]
pub struct View {
    pub start: usize,
    pub dirty: Vec<u8>,
    pub scroll: isize,
    pub width: usize,
    pub height: usize,
    pub cols_fixed: bool,
    pub rows: usize,
    pub cols: usize,
    pub pos_digits: usize,
    pub color: bool,
    pub theme: Theme,
    pub style: ViewStyle,
    pub status_active: bool,
}

impl View {
    pub fn new(term_is_basic: bool, theme: Theme) -> Self {
        Self::with_style(term_is_basic, theme, ViewStyle::default())
    }

    pub fn with_style(term_is_basic: bool, theme: Theme, style: ViewStyle) -> Self {
        Self {
            start: 0,
            dirty: Vec::new(),
            scroll: 0,
            width: 0,
            height: 0,
            cols_fixed: false,
            rows: 0,
            cols: 0,
            pos_digits: 4,
            color: !term_is_basic,
            theme,
            style,
            status_active: false,
        }
    }

    fn end(&self) -> usize {
        self.start + self.rows * self.cols
    }

    fn max_cols(&self) -> usize {
        let overhead = match self.style {
            ViewStyle::Pretty => {
                self.pos_digits + LEFT_BORDER_WIDTH + OFFSET_SUFFIX_WIDTH + ASCII_BORDERS_WIDTH
            }
            ViewStyle::Simple => self.pos_digits + ": ".len() + "||".len(),
        };
        if self.width <= overhead {
            return 0;
        }
        (self.width - overhead) / "xx c".len()
    }

    fn visible_rows(&self, input: &InputState) -> usize {
        if matches!(input.mode, Mode::Command | Mode::Search) || self.status_active {
            self.rows.saturating_sub(1)
        } else {
            self.rows
        }
    }

    pub fn status_line(&self) -> usize {
        match self.style {
            ViewStyle::Pretty => self.rows + 1,
            ViewStyle::Simple => self.rows.saturating_sub(1),
        }
    }

    fn clamp_line(&self, line: usize) -> usize {
        if self.height == 0 {
            0
        } else {
            min(line, self.height - 1)
        }
    }

    pub fn has_status_line(&self) -> bool {
        self.status_active
    }

    pub fn begin_status_prompt(&mut self) {
        if self.rows == 0 {
            return;
        }
        self.status_active = true;

        if self.style == ViewStyle::Pretty {
            // Show the table bottom border one row above the prompt line.
            ansi::cursor_line(self.clamp_line(self.rows));
            print!("{}", ansi::CLEAR_LINE);
            if self.color {
                print!("{}", self.theme.normal);
            }
            print!("{}", self.render_frame_border(false));
        }

        ansi::cursor_line(self.clamp_line(self.status_line()));
        print!("{}", ansi::CLEAR_LINE);
    }

    pub fn clear_status_line(&mut self) {
        self.status_active = false;
        ansi::cursor_line(self.clamp_line(self.status_line()));
        print!("{}", ansi::CLEAR_LINE);
    }

    fn render_frame_border(&self, top: bool) -> String {
        let (left, join, right) = if top {
            (BOX_TOP_LEFT, BOX_TOP_JOIN, BOX_TOP_RIGHT)
        } else {
            (BOX_BOTTOM_LEFT, BOX_BOTTOM_JOIN, BOX_BOTTOM_RIGHT)
        };

        let offset_seg = BOX_HORIZONTAL.to_string().repeat(self.pos_digits + 1);
        let hex_seg = BOX_HORIZONTAL.to_string().repeat(self.cols * 3);
        let ascii_seg = BOX_HORIZONTAL.to_string().repeat(self.cols);

        format!("{left}{offset_seg}{join}{hex_seg}{join}{ascii_seg}{right}")
    }

    fn satadd(x: usize, y: usize, bound: usize) -> usize {
        debug_assert!(bound >= 1);
        min(bound - 1, x.saturating_add(y))
    }

    fn satsub(x: usize, y: usize, floor: usize) -> usize {
        if x < y || x - y < floor { floor } else { x - y }
    }

    pub fn set_cols(&mut self, relative: bool, mut cols: isize, blob: &Blob, input: &InputState) {
        let max_cols = self.max_cols() as isize;
        if relative {
            if cols >= 0 {
                cols = Self::satadd(self.cols, cols as usize, self.max_cols().saturating_add(1))
                    as isize;
            } else {
                cols = Self::satsub(self.cols, (-cols) as usize, 0) as isize;
            }
        }

        if cols == 0 {
            if self.cols_fixed {
                self.cols_fixed = false;
                self.recompute(true, blob, input);
            }
            return;
        }

        self.cols_fixed = true;
        cols = cols.clamp(1, max_cols.max(1));
        if cols as usize != self.cols {
            self.cols = cols as usize;
            self.dirty_from(0);
        }

        self.adjust(blob, input);
    }

    pub fn recompute(&mut self, changed: bool, blob: &Blob, input: &InputState) {
        let old_rows = self.rows;
        let old_cols = self.cols;
        let digits = bit_length(max(2, blob.len()) - 1).div_ceil(4);

        if digits > self.pos_digits {
            self.pos_digits = digits;
            self.dirty_from(0);
        } else if !changed {
            return;
        }

        self.rows = match self.style {
            ViewStyle::Pretty => self.height.saturating_sub(FRAME_LINES),
            ViewStyle::Simple => self.height,
        };

        let max_cols = self.max_cols();
        if !self.cols_fixed || self.cols > max_cols {
            self.cols = max_cols;
            if self.cols > CONFIG_ROUND_COLS {
                self.cols -= self.cols % CONFIG_ROUND_COLS;
            }
            self.cols_fixed = false;
        }

        if self.rows == 0 {
            self.rows = 1;
        }
        if self.cols == 0 {
            self.cols = 1;
        }

        if self.rows == old_rows && self.cols == old_cols && self.cols > 1 {
            return;
        }

        self.dirty.resize(self.rows, 0);
        self.dirty.fill(0);
        self.dirty_from(0);

        self.adjust(blob, input);
        print!("{}", ansi::CLEAR_SCREEN);
    }

    pub fn message(&mut self, msg: &str, color: Option<&str>) {
        if self.rows == 0 {
            return;
        }
        self.begin_status_prompt();
        if self.color
            && let Some(color) = color
        {
            print!("{color}");
        }
        print!("{:width$}  {}", "", msg, width = self.pos_digits);
        if self.color && color.is_some() {
            print!("{}", self.theme.reset);
        }
        let _ = io::stdout().flush();
    }

    pub fn error(&mut self, msg: &str) {
        self.message(msg, Some(self.theme.red));
    }

    fn printable_byte(b: u8) -> char {
        if (b as char).is_ascii_graphic() || b == b' ' {
            b as char
        } else {
            '.'
        }
    }

    fn render_line(&self, blob: &Blob, input: &InputState, off: usize, last: usize) -> String {
        let mut hex = String::new();
        let mut ascii = String::new();

        let sel_start = min(input.cur, input.sel);
        let sel_end = max(input.cur, input.sel);
        let mut last_color: Option<&'static str> = None;

        if self.color && self.style == ViewStyle::Pretty {
            hex.push_str(self.theme.normal);
        }

        if off <= input.cur && input.cur < off + self.cols {
            let marker = if input.mode_insert { '+' } else { '>' };
            match self.style {
                ViewStyle::Pretty => {
                    hex.push(BOX_VERTICAL);
                    if self.color {
                        hex.push_str(self.theme.yellow);
                    }
                    hex.push_str(&format!(
                        "{:0width$x}{marker}",
                        input.cur,
                        width = self.pos_digits
                    ));
                    if self.color {
                        hex.push_str(self.theme.normal);
                    }
                    hex.push(BOX_VERTICAL);
                }
                ViewStyle::Simple => {
                    if self.color {
                        hex.push_str(self.theme.yellow);
                    }
                    let digits_width = self.pos_digits * 4;
                    let max_visible = 1usize
                        .checked_shl(digits_width as u32)
                        .unwrap_or(usize::MAX);
                    let space = if input.cur >= max_visible { "" } else { " " };
                    hex.push_str(&format!(
                        "{:0width$x}{marker}{space}",
                        input.cur,
                        width = self.pos_digits
                    ));
                    if self.color {
                        hex.push_str(self.theme.normal);
                    }
                }
            }
        } else {
            match self.style {
                ViewStyle::Pretty => {
                    hex.push_str(&format!(
                        "{}{:0width$x} {}",
                        BOX_VERTICAL,
                        off,
                        BOX_VERTICAL,
                        width = self.pos_digits
                    ));
                }
                ViewStyle::Simple => {
                    hex.push_str(&format!("{:0width$x}: ", off, width = self.pos_digits));
                }
            }
        }

        for j in 0..self.cols {
            let idx = off + j;
            let (b, digits) = if idx < blob.len() {
                let b = blob.at(idx);
                (b, format!("{b:02x}"))
            } else {
                (b' ', "  ".to_string())
            };

            let in_selection = input.mode == Mode::Select && idx >= sel_start && idx <= sel_end;

            if idx >= last {
                for _ in j..self.cols {
                    hex.push_str("   ");
                    ascii.push(' ');
                }
                break;
            }

            if idx == input.cur {
                let next_color = if idx >= blob.len() {
                    self.theme.red
                } else {
                    self.theme.yellow
                };
                if self.color && Some(next_color) != last_color {
                    hex.push_str(next_color);
                    ascii.push_str(next_color);
                }
                hex.push_str(ansi::INVERSE_VIDEO_ON);
                ascii.push_str(ansi::INVERSE_VIDEO_ON);

                if !input.mode_ascii {
                    let mut chars = digits.chars();
                    let first = chars.next().unwrap_or('0');
                    let second = chars.next().unwrap_or('0');

                    hex.push_str(ansi::BOLD_ON);
                    if input.mode == Mode::Input && !input.low_nibble {
                        hex.push_str(ansi::UNDERLINE_ON);
                    }
                    hex.push(first);
                    if input.mode == Mode::Input {
                        if input.low_nibble {
                            hex.push_str(ansi::UNDERLINE_ON);
                        } else {
                            hex.push_str(ansi::UNDERLINE_OFF);
                        }
                    }
                    hex.push(second);
                    if input.mode == Mode::Input && input.low_nibble {
                        hex.push_str(ansi::UNDERLINE_OFF);
                    }
                    hex.push_str(ansi::BOLD_OFF);
                } else {
                    hex.push_str(&digits);
                }

                if input.mode == Mode::Input && input.mode_ascii {
                    ascii.push_str(ansi::BOLD_ON);
                    ascii.push_str(ansi::UNDERLINE_ON);
                    ascii.push(Self::printable_byte(b));
                    ascii.push_str(ansi::UNDERLINE_OFF);
                    ascii.push_str(ansi::BOLD_OFF);
                } else {
                    ascii.push(Self::printable_byte(b));
                }

                hex.push_str(ansi::INVERSE_VIDEO_OFF);
                ascii.push_str(ansi::INVERSE_VIDEO_OFF);
                last_color = Some(next_color);
            } else {
                let next_color = if in_selection {
                    self.theme.yellow
                } else if (b as char).is_ascii_alphanumeric() {
                    self.theme.cyan
                } else if (b as char).is_ascii_graphic() || b == b' ' {
                    self.theme.blue
                } else if b == 0 {
                    self.theme.red
                } else {
                    self.theme.normal
                };

                if self.color && Some(next_color) != last_color {
                    hex.push_str(next_color);
                    ascii.push_str(next_color);
                }

                ascii.push(Self::printable_byte(b));
                hex.push_str(&digits);
                last_color = Some(next_color);
            }

            if self.color {
                hex.push(' ');
            } else if input.mode == Mode::Select && idx + 1 == sel_start {
                hex.push('<');
            } else if input.mode == Mode::Select && idx == sel_end {
                hex.push('>');
            } else if in_selection {
                hex.push('_');
            } else {
                hex.push(' ');
            }
        }

        if self.color {
            hex.push_str(self.theme.normal);
        }
        match self.style {
            ViewStyle::Pretty => format!(
                "{hex}{}{ascii}{}{}",
                BOX_VERTICAL,
                if self.color { self.theme.reset } else { "" },
                BOX_VERTICAL,
            ),
            ViewStyle::Simple => format!(
                "{hex}|{ascii}{}|",
                if self.color { self.theme.reset } else { "" }
            ),
        }
    }

    pub fn update(&mut self, blob: &Blob, input: &InputState, _term_is_basic: bool) {
        if matches!(input.mode, Mode::Command | Mode::Search) {
            print!("{}", ansi::HIDE_CURSOR);
        }

        let visible_rows = self.visible_rows(input);
        let last = max(blob.len(), input.cur + 1);

        if self.scroll != 0 {
            self.dirty_from(0);
            self.scroll = 0;
        }

        match self.style {
            ViewStyle::Pretty => {
                ansi::cursor_line(self.clamp_line(0));
                print!("{}", ansi::CLEAR_LINE);
                if self.color {
                    print!("{}", self.theme.normal);
                }
                print!("{}", self.render_frame_border(true));

                for line in 0..visible_rows {
                    if self.dirty[line] == 0 {
                        continue;
                    }
                    self.dirty[line] -= 1;
                    if self.dirty[line] != 0 {
                        continue;
                    }
                    let off = self.start + line * self.cols;
                    ansi::cursor_line(self.clamp_line(line + 1));
                    print!("{}", ansi::CLEAR_LINE);
                    let rendered = self.render_line(blob, input, off, last);
                    print!("{rendered}");
                }

                ansi::cursor_line(self.clamp_line(visible_rows + 1));
                print!("{}", ansi::CLEAR_LINE);
                if self.color {
                    print!("{}", self.theme.normal);
                }
                print!("{}", self.render_frame_border(false));
            }
            ViewStyle::Simple => {
                for line in 0..visible_rows {
                    if self.dirty[line] == 0 {
                        continue;
                    }
                    self.dirty[line] -= 1;
                    if self.dirty[line] != 0 {
                        continue;
                    }
                    let off = self.start + line * self.cols;
                    ansi::cursor_line(self.clamp_line(line));
                    print!("{}", ansi::CLEAR_LINE);
                    let rendered = self.render_line(blob, input, off, last);
                    print!("{rendered}");
                }
            }
        }

        let _ = io::stdout().flush();
    }

    pub fn dirty_at(&mut self, pos: usize) {
        self.dirty_from_to(pos, pos + 1);
    }

    pub fn dirty_from(&mut self, from: usize) {
        self.dirty_from_to(from, self.end());
    }

    pub fn dirty_from_to(&mut self, mut from: usize, mut to: usize) {
        from = max(self.start, from);
        to = min(self.end(), to);
        if from >= to {
            return;
        }
        let lfrom = (from - self.start) / self.cols;
        let lto = (to - self.start).div_ceil(self.cols);
        for i in lfrom..lto {
            self.dirty[i] = max(self.dirty[i], 1);
        }
    }

    pub fn adjust(&mut self, blob: &Blob, input: &InputState) {
        let old_start = self.start;

        assert!(input.cur <= blob.len());

        if input.cur >= self.end() && !blob.is_empty() {
            let rows_shift =
                (input.cur + 1 - self.end() + self.cols - 1).div_ceil(self.cols) * self.cols;
            self.start = Self::satadd(self.start, rows_shift, blob.len());
        }

        if input.cur < self.start {
            let rows_shift =
                (self.start - input.cur + self.cols - 1).div_ceil(self.cols) * self.cols;
            self.start = Self::satsub(self.start, rows_shift, 0);
        }

        assert!(input.cur >= self.start);
        assert!(input.cur < self.end());

        if self.start == old_start {
            return;
        }

        let delta = self.start as isize - old_start as isize;
        if delta % self.cols as isize != 0 {
            self.dirty_from(0);
            return;
        }

        self.scroll = delta / self.cols as isize;
        if self.scroll.unsigned_abs() > self.rows {
            self.scroll = 0;
            self.dirty_from(0);
            return;
        }

        if self.scroll > 0 {
            let shift = self.scroll as usize;
            self.dirty.copy_within(shift..self.rows, 0);
            for i in self.rows - shift..self.rows {
                self.dirty[i] = 1;
            }
        } else if self.scroll < 0 {
            let shift = self.scroll.unsigned_abs();
            self.dirty.copy_within(0..self.rows - shift, shift);
            for i in 0..shift {
                self.dirty[i] = 1;
            }
        }
    }
}
