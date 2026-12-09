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

/// Stop words removed by `content_words` (Arch 6.8 `STOP_WORDS`; S167-X11).
const STOP_WORDS: [&str; 23] = [
    "and", "the", "is", "are", "a", "an", "of", "to", "in", "on", "for", "with", "by", "at",
    "from", "as", "or", "be", "was", "were", "it", "this", "that",
];

/// Returns `words(text)` without the stop words, keeping the order and
/// repeats of the remaining words (R-793; S167-X11).
pub fn content_words(text: &str) -> Vec<String> {
    words(text)
        .into_iter()
        .filter(|word| !STOP_WORDS.contains(&word.as_str()))
        .collect()
}
