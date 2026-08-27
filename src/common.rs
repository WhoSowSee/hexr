pub(crate) const CONFIG_ROUND_COLS: usize = 0x8;
pub(crate) const CONFIG_LARGE_FILESIZE: usize = 256 * (1 << 20);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChangeType {
    Replace,
    Insert,
    Delete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Input,
    Select,
    Command,
    Search,
}

pub(crate) fn is_printable_ascii(c: char) -> bool {
    c.is_ascii() && !c.is_ascii_control()
}

pub(crate) fn parse_usize_auto(src: &str) -> Option<usize> {
    if src.is_empty() {
        return None;
    }

    if let Some(rest) = src.strip_prefix("0x").or_else(|| src.strip_prefix("0X")) {
        usize::from_str_radix(rest, 16).ok()
    } else if src.len() > 1 && src.starts_with('0') {
        usize::from_str_radix(&src[1..], 8).ok()
    } else {
        src.parse().ok()
    }
}
