#[test]
fn unhex_parses_with_spaces() {
    assert_eq!(unhex("41 42 43"), Some(vec![0x41, 0x42, 0x43]));
    assert_eq!(unhex("0a0B"), Some(vec![0x0a, 0x0b]));
}

#[test]
fn utf8_to_ucs2_is_little_endian() {
    assert_eq!(utf8_to_ucs2("A"), Some(vec![0x41, 0x00]));
    assert_eq!(utf8_to_ucs2("Ж"), Some(vec![0x16, 0x04]));
}

#[test]
fn parse_usize_auto_supports_decimal_octal_and_hex() {
    assert_eq!(parse_usize_auto("42"), Some(42));
    assert_eq!(parse_usize_auto("052"), Some(42));
    assert_eq!(parse_usize_auto("0x2a"), Some(42));
}

#[test]
fn key_bindings_parse_supported_names() {
    assert_eq!(
        KeyBindings::from_name("standard"),
        Some(KeyBindings::Standard)
    );
    assert_eq!(KeyBindings::from_name("vim"), Some(KeyBindings::Vim));
    assert_eq!(KeyBindings::from_name("unknown"), None);
}
