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
