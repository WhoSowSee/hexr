pub(crate) const COLOR_RED: &str = "\x1b[31m";
pub(crate) const COLOR_GREEN: &str = "\x1b[32m";
pub(crate) const COLOR_YELLOW: &str = "\x1b[33m";
pub(crate) const COLOR_BLUE: &str = "\x1b[34m";
pub(crate) const COLOR_CYAN: &str = "\x1b[36m";
pub(crate) const COLOR_NORMAL: &str = "\x1b[39m";

pub(crate) const BOLD_ON: &str = "\x1b[1m";
pub(crate) const BOLD_OFF: &str = "\x1b[22m";
pub(crate) const UNDERLINE_ON: &str = "\x1b[4m";
pub(crate) const UNDERLINE_OFF: &str = "\x1b[24m";
pub(crate) const INVERSE_VIDEO_ON: &str = "\x1b[7m";
pub(crate) const INVERSE_VIDEO_OFF: &str = "\x1b[27m";

pub(crate) const CLEAR_SCREEN: &str = "\x1b[2J";
pub(crate) const CLEAR_LINE: &str = "\x1b[K";

pub(crate) const SHOW_CURSOR: &str = "\x1b[?25h";
pub(crate) const HIDE_CURSOR: &str = "\x1b[?25l";

pub(crate) const ENTER_ALTERNATE_SCREEN: &str = "\x1b[?1049h\x1b[0;0H";
pub(crate) const LEAVE_ALTERNATE_SCREEN: &str = "\x1b[?1049l";

pub(crate) fn cursor_line(n: usize) {
    print!("\x1b[{}H", n + 1);
}

pub(crate) fn cursor_column(n: usize) {
    print!("\x1b[{}G", n + 1);
}
