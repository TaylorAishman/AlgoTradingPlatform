use pt_text::normalize::clean;

const DROPPED: [u32; 18] = [
    0x00AD, 0x061C, 0x180E, 0x200B, 0x200D, 0x200F, 0x202A, 0x202E, 0x2060, 0x2064, 0x2066, 0x206F,
    0xFEFF, 0xFFF9, 0xFFFB, 0xE0000, 0xE0001, 0xE007F,
];

const KEPT: [u32; 6] = [0x00AC, 0x00AE, 0x2010, 0x2065, 0xFFFC, 0xE0080];

fn between(c: u32) -> Vec<u8> {
    let ch = char::from_u32(c).expect("valid code point");
    format!("a{ch}b").into_bytes()
}

// R-879: each listed format character is dropped.
#[test]
fn clean_drops_each_listed_format_character() {
    for c in DROPPED {
        let out = clean(&between(c), 100);
        assert_eq!(out.text, "ab", "U+{c:04X}");
        assert!(!out.truncated, "U+{c:04X}");
    }
}

// R-879: the neighbours of the list are kept.
#[test]
fn clean_keeps_the_neighbours_of_the_format_list() {
    for c in KEPT {
        let ch = char::from_u32(c).expect("valid code point");
        let out = clean(&between(c), 100);
        assert_eq!(out.text, format!("a{ch}b"), "U+{c:04X}");
        assert_eq!(out.text.chars().count(), 3, "U+{c:04X}");
        assert!(!out.truncated, "U+{c:04X}");
    }
}

// R-879: a dropped character between spaces leaves one space.
#[test]
fn clean_collapses_space_around_a_dropped_format_character() {
    let out = clean("a \u{200B} b".as_bytes(), 100);
    assert_eq!(out.text, "a b");
    assert!(!out.truncated);
}

// R-879: a format character alone gives the empty text.
#[test]
fn clean_of_a_lone_byte_order_mark_is_empty() {
    let out = clean("\u{FEFF}".as_bytes(), 100);
    assert_eq!(out.text, "");
    assert!(!out.truncated);
}

// R-879 edge: two format characters in a row are both dropped.
#[test]
fn clean_drops_two_format_characters_in_a_row() {
    let out = clean("a\u{200B}\u{FEFF}b".as_bytes(), 100);
    assert_eq!(out.text, "ab");
    assert!(!out.truncated);
}

// R-879: a dropped character does not count toward the cap.
#[test]
fn clean_does_not_count_dropped_format_characters_toward_the_cap() {
    let fits = clean("a\u{200B}b".as_bytes(), 2);
    assert_eq!(fits.text, "ab");
    assert!(!fits.truncated);

    let cut = clean("a\u{200B}bc".as_bytes(), 2);
    assert_eq!(cut.text, "ab");
    assert!(cut.truncated);
}
