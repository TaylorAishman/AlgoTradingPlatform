use pt_text::normalize::clean;

const RANGES: [(u32, u32); 6] = [
    (0x200B, 0x200F),
    (0x202A, 0x202E),
    (0x2060, 0x2064),
    (0x2066, 0x206F),
    (0xFFF9, 0xFFFB),
    (0xE0000, 0xE007F),
];

fn ch(c: u32) -> char {
    char::from_u32(c).expect("valid code point")
}

fn format_list() -> Vec<char> {
    let singles = [0x00AD_u32, 0x061C, 0x180E, 0xFEFF];
    singles
        .into_iter()
        .chain(RANGES.into_iter().flat_map(|(lo, hi)| lo..=hi))
        .map(ch)
        .collect()
}

fn between(c: char) -> Vec<u8> {
    format!("a{c}b").into_bytes()
}

// R-945 (1): the list built from the bounds holds 160 code points.
#[test]
fn format_list_holds_160_code_points() {
    assert_eq!(format_list().len(), 160);
}

// R-945 (2): each code point of the list is dropped.
#[test]
fn clean_drops_every_code_point_of_the_format_list() {
    for c in format_list() {
        let out = clean(&between(c), 100);
        assert_eq!(out.text, "ab", "U+{:04X}", u32::from(c));
        assert!(!out.truncated, "U+{:04X}", u32::from(c));
    }
}

// R-945 (3): the whole list between two letters, with the cap.
#[test]
fn clean_does_not_count_the_whole_format_list_toward_the_cap() {
    let all: String = format_list().into_iter().collect();
    let raw = format!("a{all}b").into_bytes();

    let two = clean(&raw, 2);
    assert_eq!(two.text, "ab");
    assert!(!two.truncated);

    let one = clean(&raw, 1);
    assert_eq!(one.text, "a");
    assert!(one.truncated);

    let alone = clean(all.as_bytes(), 0);
    assert_eq!(alone.text, "");
    assert!(!alone.truncated);
}

// R-945 (4): code points next to a range, and format characters outside the list, are kept.
#[test]
fn clean_keeps_code_points_next_to_the_format_ranges() {
    let kept = [
        0x061B_u32, 0x061D, 0x180D, 0x180F, 0x2070, 0xFEFE, 0xFF00, 0xFFF8, 0xDFFFF, 0x0600,
        0x1D173,
    ];
    for c in kept {
        let c = ch(c);
        let out = clean(&between(c), 100);
        assert_eq!(out.text, format!("a{c}b"), "U+{:04X}", u32::from(c));
        assert!(!out.truncated, "U+{:04X}", u32::from(c));
    }
}

// R-945 (5): white space next to a range is white space.
#[test]
fn clean_treats_white_space_next_to_the_format_ranges_as_a_space() {
    for c in [0x200A_u32, 0x2029, 0x202F, 0x205F] {
        let c = ch(c);
        let out = clean(&between(c), 100);
        assert_eq!(out.text, "a b", "U+{:04X}", u32::from(c));
        assert!(!out.truncated, "U+{:04X}", u32::from(c));
    }
}
