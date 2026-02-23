use std::num::ParseIntError;

pub const CONFIG_ROUND_COLS: usize = 0x8;
pub const CONFIG_LARGE_FILESIZE: usize = 256 * (1 << 20);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeType {
    Replace,
    Insert,
    Delete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Input,
    Select,
    Command,
    Search,
}

pub fn bit_length(mut n: usize) -> usize {
    let mut bits = 0;
    loop {
        bits += 1;
        n >>= 1;
        if n == 0 {
            return bits;
        }
    }
}

pub fn absdiff(x: usize, y: usize) -> usize {
    x.abs_diff(y)
}

pub fn is_printable_ascii(c: char) -> bool {
    c.is_ascii() && !c.is_ascii_control()
}

pub fn parse_u64_auto(src: &str) -> Option<u64> {
    if src.is_empty() {
        return None;
    }

    fn parse_radix(input: &str, radix: u32) -> Result<u64, ParseIntError> {
        u64::from_str_radix(input, radix)
    }

    if let Some(rest) = src.strip_prefix("0x").or_else(|| src.strip_prefix("0X")) {
        parse_radix(rest, 16).ok()
    } else if src.len() > 1 && src.starts_with('0') {
        parse_radix(&src[1..], 8).ok()
    } else {
        parse_radix(src, 10).ok()
    }
}
