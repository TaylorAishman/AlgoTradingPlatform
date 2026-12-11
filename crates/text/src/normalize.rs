//! Cleaning of raw text: decoding, normalization and truncation.

/// Version of the cleaning rules; a stored document records the version that
/// produced it.
pub const SANITIZER_VERSION: u32 = 1;

/// Text after cleaning, with a flag set when the length cap cut it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cleaned {
    pub text: String,
    pub truncated: bool,
}

/// Decodes `raw` lossily, removes control characters and the invisible format
/// characters of the format list, collapses every run of white space to one
/// space, trims both ends and keeps at most `max_chars` characters.
pub fn clean(raw: &[u8], max_chars: usize) -> Cleaned {
    let decoded = String::from_utf8_lossy(raw);
    let mut text = String::new();
    let mut pending_space = false;
    for c in decoded.chars() {
        if c.is_whitespace() {
            pending_space = true;
            continue;
        }
        if c.is_control() {
            continue;
        }
        // Format list of Arch 6.8: invisible format characters (D-167).
        let is_format = matches!(
            c,
            '\u{00AD}'
                | '\u{061C}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2060}'..='\u{2064}'
                | '\u{2066}'..='\u{206F}'
                | '\u{FEFF}'
                | '\u{FFF9}'..='\u{FFFB}'
                | '\u{E0000}'..='\u{E007F}'
        );
        if is_format {
            continue;
        }
        if pending_space && !text.is_empty() {
            text.push(' ');
        }
        pending_space = false;
        text.push(c);
    }

    let mut kept = String::new();
    let mut truncated = false;
    for (count, c) in text.chars().enumerate() {
        if count == max_chars {
            truncated = true;
            break;
        }
        kept.push(c);
    }
    let kept = kept.trim_end().to_string();

    Cleaned {
        text: kept,
        truncated,
    }
}
