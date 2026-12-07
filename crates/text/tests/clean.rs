use pt_text::normalize::clean;

// R-790: control characters removed, white space collapsed, invalid UTF-8 replaced.
#[test]
fn clean_removes_controls_collapses_space_and_replaces_invalid_bytes() {
    let out = clean(b"a\x00b\r\n\tc  d\xff", 100);
    assert_eq!(out.text, "ab c d\u{fffd}");
    assert!(!out.truncated);
}

// R-790: the cap counts characters, not bytes.
#[test]
fn clean_caps_length_in_characters_and_flags_truncation() {
    let out = clean("héllo wörld".as_bytes(), 5);
    assert_eq!(out.text, "héllo");
    assert!(out.truncated);
}

// R-790: empty input gives empty text.
#[test]
fn clean_of_empty_input_is_empty_and_not_truncated() {
    let out = clean(b"", 10);
    assert_eq!(out.text, "");
    assert!(!out.truncated);
}

// R-790: leading and trailing white space is removed.
#[test]
fn clean_trims_leading_and_trailing_white_space() {
    let out = clean(b"  \t\n hello world \r\n ", 100);
    assert_eq!(out.text, "hello world");
    assert!(!out.truncated);
}
