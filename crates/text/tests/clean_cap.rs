use pt_text::normalize::clean;

// R-880: the cut leaves a space, which is removed; truncated is set.
#[test]
fn clean_cap_cutting_after_a_space_removes_the_space() {
    let out = clean(b"abc def", 4);
    assert_eq!(out.text, "abc");
    assert!(out.truncated);
}

// R-880: cap one under the length.
#[test]
fn clean_cap_three_gives_abc_truncated() {
    let out = clean(b"abc def", 3);
    assert_eq!(out.text, "abc");
    assert!(out.truncated);
}

// R-880: cap one under the 7-character length cuts the last character.
#[test]
fn clean_cap_six_gives_abc_de_truncated() {
    let out = clean(b"abc def", 6);
    assert_eq!(out.text, "abc de");
    assert!(out.truncated);
}

// R-880: cap equal to the length is not truncated.
#[test]
fn clean_cap_equal_to_length_is_not_truncated() {
    let out = clean(b"abc def", 7);
    assert_eq!(out.text, "abc def");
    assert!(!out.truncated);
}

// R-880: cap above the length is not truncated.
#[test]
fn clean_cap_above_length_is_not_truncated() {
    let out = clean(b"abc def", 8);
    assert_eq!(out.text, "abc def");
    assert!(!out.truncated);
}

// R-880: cap 0 on non-empty cleaned text.
#[test]
fn clean_cap_zero_on_text_gives_empty_truncated() {
    let out = clean(b"abc", 0);
    assert_eq!(out.text, "");
    assert!(out.truncated);
}

// R-880: cap 0 on empty input.
#[test]
fn clean_cap_zero_on_empty_input_is_not_truncated() {
    let out = clean(b"", 0);
    assert_eq!(out.text, "");
    assert!(!out.truncated);
}

// R-880: input that cleans to nothing is not truncated at cap 0.
#[test]
fn clean_cap_zero_on_input_cleaning_to_nothing_is_not_truncated() {
    let out = clean(b" \x00 ", 0);
    assert_eq!(out.text, "");
    assert!(!out.truncated);
}

// R-880: a control character between letters is removed.
#[test]
fn clean_control_between_letters_is_removed() {
    let out = clean(b"a\x00b", 100);
    assert_eq!(out.text, "ab");
    assert!(!out.truncated);
}

// R-880: white space around a control character collapses to one space.
#[test]
fn clean_spaces_around_control_collapse_to_one_space() {
    let out = clean(b"a \x00 b", 100);
    assert_eq!(out.text, "a b");
    assert!(!out.truncated);
}

// R-880: U+0085, U+00A0 and U+2028 are white space, which wins over control.
#[test]
fn clean_unicode_white_space_wins_over_control() {
    for ch in ['\u{0085}', '\u{00A0}', '\u{2028}'] {
        let raw = format!("a{ch}b");
        let out = clean(raw.as_bytes(), 100);
        assert_eq!(out.text, "a b", "U+{:04X}", u32::from(ch));
        assert!(!out.truncated);
    }
}
