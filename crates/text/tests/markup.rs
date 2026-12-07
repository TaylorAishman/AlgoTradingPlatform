use pt_text::markup::strip_markup;
use pt_text::normalize::clean;

fn cleaned(html: &str) -> String {
    clean(strip_markup(html).as_bytes(), 10_000).text
}

// R-791 (S165-R34, S165-C013): the pinned example.
#[test]
fn strip_markup_drops_numeric_table_tags_script_and_style_and_decodes_ampersand() {
    let html = "<p>Risk &amp; return</p><table><tr><td>123 456</td><td>78</td></tr></table>\
                <table><tr><td>Segment note only</td></tr></table>\
                <script>x()</script><style>p{}</style>";
    assert_eq!(cleaned(html), "Risk & return Segment note only");
}

// R-791: the six entities of Arch 6.8 are decoded.
#[test]
fn strip_markup_decodes_the_six_entities() {
    assert_eq!(
        cleaned("<p>a &amp; b &lt; c &gt; d &quot;e&quot; f&#39;s g&nbsp;h</p>"),
        "a & b < c > d \"e\" f's g h"
    );
}

// R-791: `<TABLE>` in upper case is treated as `<table>`.
#[test]
fn strip_markup_treats_upper_case_table_as_a_table() {
    assert_eq!(
        cleaned("<p>keep</p><TABLE><TR><TD>123 456 789</TD></TR></TABLE>"),
        "keep"
    );
}

// R-791: a table of mostly text with few digits is kept (share well below 15%).
#[test]
fn strip_markup_keeps_a_table_with_a_low_digit_share() {
    assert_eq!(
        cleaned("<table><tr><td>Segment note only for 2024 results and outlook</td></tr></table>"),
        "Segment note only for 2024 results and outlook"
    );
}

// R-791: an unclosed `<table` at the end drops the rest.
#[test]
fn strip_markup_drops_everything_after_an_unclosed_table() {
    assert_eq!(cleaned("<p>before</p><table><tr><td>after text"), "before");
}

// R-791: an unknown entity is kept as written.
#[test]
fn strip_markup_keeps_an_unknown_entity_as_written() {
    assert_eq!(cleaned("<p>a &unknown; b</p>"), "a &unknown; b");
}

// R-791: script and style content is removed with its tags.
#[test]
fn strip_markup_removes_script_and_style_content() {
    assert_eq!(
        cleaned("<p>one</p><script>var a = 1;</script><style>b { color: red }</style><p>two</p>"),
        "one two"
    );
}

// R-791 edge case: a table whose non-space characters are exactly 15% digits
// (3 of 20) is kept.
#[test]
fn strip_markup_keeps_a_table_with_exactly_15_percent_digits() {
    assert_eq!(
        cleaned("<p>x</p><table><tr><td>abcdefghijklmnopq</td><td>123</td></tr></table>"),
        "x abcdefghijklmnopq 123"
    );
}

// R-791 edge case: a table just above 15% digits (3 of 19) is dropped.
#[test]
fn strip_markup_drops_a_table_just_above_15_percent_digits() {
    assert_eq!(
        cleaned("<p>x</p><table><tr><td>abcdefghijklmnop</td><td>123</td></tr></table>"),
        "x"
    );
}

// R-791: a nested table ends at its own closing tag, so a numeric outer table
// is dropped whole.
#[test]
fn strip_markup_drops_a_numeric_outer_table_with_a_nested_table() {
    let html = "<p>x</p><table><tr><td><table><tr><td>x</td></tr></table></td></tr>\
                <tr><td>1 2 3 4 5</td></tr></table>";
    assert_eq!(cleaned(html), "x");
}

// R-791: the digit share is measured after entities are decoded, so `&nbsp;`
// counts as white space and an all-digit table is dropped.
#[test]
fn strip_markup_counts_nbsp_as_white_space_in_the_digit_share() {
    assert_eq!(
        cleaned("<p>x</p><table><tr><td>&nbsp;&nbsp;&nbsp;</td><td>12</td></tr></table>"),
        "x"
    );
}
