//! Removal of markup from HTML text.

/// The six entities decoded by `strip_markup` (architecture section 6.8).
const ENTITIES: [(&str, char); 6] = [
    ("&amp;", '&'),
    ("&lt;", '<'),
    ("&gt;", '>'),
    ("&quot;", '"'),
    ("&#39;", '\''),
    ("&nbsp;", '\u{a0}'),
];

/// Removes every `<table>` element whose share of digits among non-space
/// characters exceeds 15%, then `<script>` and `<style>` elements with their
/// content, then every tag, and decodes the six entities of architecture
/// section 6.8. Tag names are matched without regard to case. An element left
/// open at the end of the text drops the rest of the text. Each removed tag or
/// element leaves one space, which `clean` collapses.
pub fn strip_markup(html: &str) -> String {
    let text = remove_elements(html, "table", true, is_numeric_table);
    let text = remove_elements(&text, "script", false, |_| true);
    let text = remove_elements(&text, "style", false, |_| true);
    let text = remove_tags(&text);
    decode_entities(&text)
}

/// Removes each `<name ...>...</name>` element for which `drop_if` holds,
/// replacing it with one space. An element with no closing tag drops the rest.
/// When `nests` holds, an element ends at its own closing tag, counting nested
/// elements of the same name; a kept element is scanned on, so the elements
/// nested in it are judged on their own.
fn remove_elements(html: &str, name: &str, nests: bool, drop_if: fn(&str) -> bool) -> String {
    let lower = html.to_ascii_lowercase();
    let mut out = String::new();
    let mut pos = 0;
    while let Some(start) = find_open_tag(&lower, name, pos) {
        out.push_str(&html[pos..start]);
        let Some(end) = find_element_end(&lower, name, start, nests) else {
            return out;
        };
        let element = &html[start..end];
        if drop_if(element) {
            out.push(' ');
            pos = end;
        } else if nests {
            out.push('<');
            pos = start + 1;
        } else {
            out.push_str(element);
            pos = end;
        }
    }
    out.push_str(&html[pos..]);
    out
}

/// Returns the index just past the closing tag of the element that opens at
/// `start` in lower-case text, or `None` when it is never closed. When `nests`
/// holds, each nested opening tag of the same name needs its own closing tag.
fn find_element_end(lower: &str, name: &str, start: usize, nests: bool) -> Option<usize> {
    let mut depth = 1;
    let mut pos = start + 1;
    loop {
        let (close_at, close_end) = find_close_tag(lower, name, pos)?;
        let nested_open = if nests {
            find_open_tag(lower, name, pos).filter(|&open| open < close_at)
        } else {
            None
        };
        match nested_open {
            Some(open) => {
                depth += 1;
                pos = open + 1;
            }
            None => {
                depth -= 1;
                pos = close_end;
                if depth == 0 {
                    return Some(pos);
                }
            }
        }
    }
}

/// Finds the next closing tag of `name` at or after `from` in lower-case text:
/// `</name`, zero or more white-space characters, then `>`. Returns the index
/// of its `<` and the index just past its `>`.
fn find_close_tag(lower: &str, name: &str, from: usize) -> Option<(usize, usize)> {
    let close = format!("</{name}");
    let mut pos = from;
    while let Some(offset) = lower[pos..].find(&close) {
        let start = pos + offset;
        let after = start + close.len();
        let mut end = after;
        for c in lower[after..].chars() {
            if c == '>' {
                return Some((start, end + c.len_utf8()));
            }
            if !c.is_whitespace() {
                break;
            }
            end += c.len_utf8();
        }
        pos = after;
    }
    None
}

/// Finds the next opening tag `<name` at or after `from` in lower-case text,
/// where the name is followed by `>`, `/`, white space or the end of the text.
fn find_open_tag(lower: &str, name: &str, from: usize) -> Option<usize> {
    let open = format!("<{name}");
    let mut pos = from;
    while let Some(offset) = lower[pos..].find(&open) {
        let start = pos + offset;
        let after = start + open.len();
        let ends_name = match lower[after..].chars().next() {
            None => true,
            Some(c) => c == '>' || c == '/' || c.is_whitespace(),
        };
        if ends_name {
            return Some(start);
        }
        pos = after;
    }
    None
}

/// True when digits are more than 15% of the non-space characters of the
/// table's text, its tags left out and its entities decoded (so `&nbsp;` is
/// white space).
fn is_numeric_table(element: &str) -> bool {
    let text = decode_entities(&remove_tags(element));
    let non_space = text.chars().filter(|c| !c.is_whitespace()).count();
    let digits = text.chars().filter(char::is_ascii_digit).count();
    digits.saturating_mul(100) > non_space.saturating_mul(15)
}

/// Replaces every tag `<...>` with one space. A tag with no closing `>` drops
/// the rest of the text.
fn remove_tags(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        if in_tag {
            if c == '>' {
                in_tag = false;
            }
        } else if c == '<' {
            in_tag = true;
            out.push(' ');
        } else {
            out.push(c);
        }
    }
    out
}

/// Decodes the six entities of `ENTITIES`; any other `&` is kept as written.
fn decode_entities(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        match ENTITIES.iter().find(|(name, _)| rest.starts_with(name)) {
            Some((name, decoded)) => {
                out.push(*decoded);
                rest = &rest[name.len()..];
            }
            None => {
                out.push('&');
                rest = &rest['&'.len_utf8()..];
            }
        }
    }
    out.push_str(rest);
    out
}
