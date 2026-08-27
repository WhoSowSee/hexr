use std::cmp::{max, min};
use std::io::{self, Write};

use crate::ansi;
use crate::blob::Blob;
use crate::common::{CONFIG_ROUND_COLS, Mode};
use crate::editor::{InputState, KeyBindings};
use crate::shortcuts::{SHARED_SHORTCUTS, STANDARD_SHORTCUTS, ShortcutEntry, VIM_SHORTCUTS};
use crate::theme::Theme;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum ViewStyle {
    #[default]
    Pretty,
    Simple,
}

impl ViewStyle {
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        if name.eq_ignore_ascii_case("pretty") {
            Some(Self::Pretty)
        } else if name.eq_ignore_ascii_case("simple") {
            Some(Self::Simple)
        } else {
            None
        }
    }

    pub(crate) fn available_names() -> &'static [&'static str] {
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

pub(crate) struct View {
    pub(crate) start: usize,
    pub(crate) dirty: Vec<bool>,
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) cols_fixed: bool,
    pub(crate) rows: usize,
    pub(crate) cols: usize,
    pub(crate) pos_digits: usize,
    pub(crate) color: bool,
    pub(crate) theme: Theme,
    pub(crate) style: ViewStyle,
    pub(crate) status_active: bool,
    pub(crate) shortcuts_visible: bool,
    pub(crate) shortcuts_scroll: usize,
}

impl View {
    pub(crate) fn with_style(term_is_basic: bool, theme: Theme, style: ViewStyle) -> Self {
        Self {
            start: 0,
            dirty: Vec::new(),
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
            shortcuts_visible: false,
            shortcuts_scroll: 0,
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

    pub(crate) fn status_line(&self) -> usize {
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

    pub(crate) fn has_status_line(&self) -> bool {
        self.status_active
    }

    pub(crate) fn begin_status_prompt(&mut self) {
        if self.rows == 0 {
            return;
        }
        self.status_active = true;

        if self.style == ViewStyle::Pretty {
            // Show the table bottom border one row above the prompt line.
            self.draw_frame_border(false, self.rows);
        }

        ansi::cursor_line(self.clamp_line(self.status_line()));
        print!("{}", ansi::CLEAR_LINE);
    }

    pub(crate) fn clear_status_line(&mut self) {
        self.status_active = false;
        ansi::cursor_line(self.clamp_line(self.status_line()));
        print!("{}", ansi::CLEAR_LINE);
    }

    fn satadd(x: usize, y: usize, bound: usize) -> usize {
        debug_assert!(bound >= 1);
        min(bound - 1, x.saturating_add(y))
    }

    fn satsub(x: usize, y: usize, floor: usize) -> usize {
        if x < y || x - y < floor { floor } else { x - y }
    }

    pub(crate) fn set_cols(
        &mut self,
        relative: bool,
        cols: isize,
        blob: &Blob,
        input: &InputState,
    ) {
        let max_cols = self.max_cols();
        let requested_cols = if relative {
            if cols >= 0 {
                Self::satadd(self.cols, cols.unsigned_abs(), max_cols.saturating_add(1))
            } else {
                Self::satsub(self.cols, cols.unsigned_abs(), 0)
            }
        } else {
            usize::try_from(cols).unwrap_or(0)
        };

        if requested_cols == 0 {
            if self.cols_fixed {
                self.cols_fixed = false;
                self.recompute(true, blob, input);
            }
            return;
        }

        self.cols_fixed = true;
        let cols = requested_cols.clamp(1, max_cols.max(1));
        if cols != self.cols {
            self.cols = cols;
            self.dirty_from(0);
        }

        self.adjust(blob, input);
    }

    pub(crate) fn recompute(&mut self, changed: bool, blob: &Blob, input: &InputState) {
        let old_rows = self.rows;
        let old_cols = self.cols;
        let max_offset = max(2, blob.len()) - 1;
        let bits = (usize::BITS - max_offset.leading_zeros()) as usize;
        let digits = bits.div_ceil(4);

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

        self.dirty.resize(self.rows, false);
        self.dirty.fill(false);
        self.dirty_from(0);

        self.adjust(blob, input);
        print!("{}", ansi::CLEAR_SCREEN);
    }

    pub(crate) fn message(&mut self, msg: &str, color: Option<&str>) {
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

    pub(crate) fn error(&mut self, msg: &str) {
        self.message(msg, Some(self.theme.red));
    }

    pub(crate) fn dirty_at(&mut self, pos: usize) {
        self.dirty_from_to(pos, pos + 1);
    }

    pub(crate) fn dirty_from(&mut self, from: usize) {
        self.dirty_from_to(from, self.end());
    }

    pub(crate) fn dirty_from_to(&mut self, mut from: usize, mut to: usize) {
        from = max(self.start, from);
        to = min(self.end(), to);
        if from >= to {
            return;
        }
        let lfrom = (from - self.start) / self.cols;
        let lto = (to - self.start).div_ceil(self.cols);
        for i in lfrom..lto {
            self.dirty[i] = true;
        }
    }

    pub(crate) fn adjust(&mut self, blob: &Blob, input: &InputState) {
        let old_start = self.start;

        assert!(input.cur <= blob.len());

        if input.cur >= self.end() && !blob.is_empty() {
            let rows_shift = (input.cur + 1 - self.end()).div_ceil(self.cols) * self.cols;
            self.start = Self::satadd(self.start, rows_shift, blob.len());
        }

        if input.cur < self.start {
            let rows_shift = (self.start - input.cur).div_ceil(self.cols) * self.cols;
            self.start = Self::satsub(self.start, rows_shift, 0);
        }

        assert!(input.cur >= self.start);
        assert!(input.cur < self.end());

        if self.start == old_start {
            return;
        }
        self.dirty_from(0);
    }
}

include!("view/popup.rs");
include!("view/render.rs");

#[cfg(test)]
mod tests {
    include!("view/tests.rs");
}
