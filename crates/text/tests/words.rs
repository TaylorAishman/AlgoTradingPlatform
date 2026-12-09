//! R-792 (S167-X09, S167-X11): `words` returns lower-case runs of `a-z` of length at least 2.

use pt_text::tokens::words;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn words_splits_punctuation_digits_and_drops_single_letters() {
    // R-792 acceptance example.
    assert_eq!(
        words("The U.S. GDP rose 3.1% in Q2; it's good-ish"),
        strings(&["the", "gdp", "rose", "in", "it", "good", "ish"])
    );
}

#[test]
fn words_of_empty_text_is_empty() {
    // R-792 edge case: empty text.
    assert_eq!(words(""), Vec::<String>::new());
}

#[test]
fn words_treats_non_ascii_letters_as_separators() {
    // R-792 edge case: "Ünïted" gives ["ted"].
    assert_eq!(words("Ünïted"), strings(&["ted"]));
}
