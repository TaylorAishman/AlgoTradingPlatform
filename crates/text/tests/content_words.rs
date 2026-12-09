//! R-793 (S167-X11; Arch 6.8 STOP_WORDS): `content_words` returns `words` without the stop words.

use pt_text::tokens::content_words;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn content_words_drops_stop_words_from_acceptance_example() {
    // R-793 acceptance example.
    assert_eq!(
        content_words("The profit is up and the outlook are fine"),
        strings(&["profit", "up", "outlook", "fine"])
    );
}

#[test]
fn content_words_drops_every_listed_stop_word() {
    // R-793 / Arch 6.8 STOP_WORDS: and the is are a an of to in on for with by at from as or be
    // was were it this that (the one-letter `a` never reaches the filter, `words` drops it).
    let stops =
        "and the is are a an of to in on for with by at from as or be was were it this that";
    assert_eq!(content_words(stops), Vec::<String>::new());
}

#[test]
fn content_words_matches_stop_words_after_lower_casing() {
    // R-793: filtering applies to the lower-cased words of R-792.
    assert_eq!(
        content_words("THE Profit ARE Up"),
        strings(&["profit", "up"])
    );
}

#[test]
fn content_words_keeps_words_that_only_contain_a_stop_word() {
    // R-793: only whole words are removed.
    assert_eq!(
        content_words("theme island often thatch"),
        strings(&["theme", "island", "often", "thatch"])
    );
}

#[test]
fn content_words_removes_stop_word_split_from_an_apostrophe() {
    // R-792 splits "it's" into "it" and a dropped "s"; R-793 then removes "it".
    assert_eq!(content_words("it's good"), strings(&["good"]));
}

#[test]
fn content_words_keeps_repeated_content_words_in_order() {
    // R-793: order and duplicates of the remaining words are those of `words`.
    assert_eq!(
        content_words("gain the gain of loss"),
        strings(&["gain", "gain", "loss"])
    );
}

#[test]
fn content_words_of_empty_text_is_empty() {
    // R-793: `words` of the empty text is empty.
    assert_eq!(content_words(""), Vec::<String>::new());
}
