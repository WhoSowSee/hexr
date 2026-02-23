pub const COLOR_RED: &str = "\x1b[31m";
pub const COLOR_GREEN: &str = "\x1b[32m";
pub const COLOR_YELLOW: &str = "\x1b[33m";
pub const COLOR_BLUE: &str = "\x1b[34m";
pub const COLOR_CYAN: &str = "\x1b[36m";
pub const COLOR_NORMAL: &str = "\x1b[39m";

pub const BOLD_ON: &str = "\x1b[1m";
pub const BOLD_OFF: &str = "\x1b[22m";
pub const UNDERLINE_ON: &str = "\x1b[4m";
pub const UNDERLINE_OFF: &str = "\x1b[24m";
pub const INVERSE_VIDEO_ON: &str = "\x1b[7m";
pub const INVERSE_VIDEO_OFF: &str = "\x1b[27m";

pub const CLEAR_SCREEN: &str = "\x1b[2J";
pub const CLEAR_LINE: &str = "\x1b[K";

pub const SHOW_CURSOR: &str = "\x1b[?25h";
pub const HIDE_CURSOR: &str = "\x1b[?25l";

pub const ENTER_ALTERNATE_SCREEN: &str = "\x1b[?1049h\x1b[0;0H";
pub const LEAVE_ALTERNATE_SCREEN: &str = "\x1b[?1049l";

pub fn scroll(amount: isize) {
    if amount == 0 {
        return;
    }
    let dir = if amount > 0 { 'S' } else { 'T' };
    print!("\x1b[{}{}", amount.unsigned_abs(), dir);
}

pub fn cursor_line(n: usize) {
    print!("\x1b[{}H", n + 1);
}

pub fn cursor_column(n: usize) {
    print!("\x1b[{}G", n + 1);
}
