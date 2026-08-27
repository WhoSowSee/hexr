fn unhex_digit(c: char) -> Option<u8> {
    c.to_digit(16).and_then(|digit| u8::try_from(digit).ok())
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
        let code = u16::try_from(u32::from(c)).ok()?;
        out.extend_from_slice(&code.to_le_bytes());
    }
    Some(out)
}
