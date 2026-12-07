//! Word and content-word tokenization.

/// Shortest run of letters kept as a word.
const MIN_WORD_LEN: usize = 2;

/// Returns the words of `text`: the lower-cased text split into maximal runs
/// of `a-z`, keeping runs of length at least 2 (R-792; S167-X09, S167-X11).
/// Every other character, including non-ASCII letters, is a separator.
pub fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_ascii_alphabetic())
        .filter(|run| run.len() >= MIN_WORD_LEN)
        .map(str::to_ascii_lowercase)
        .collect()
}
