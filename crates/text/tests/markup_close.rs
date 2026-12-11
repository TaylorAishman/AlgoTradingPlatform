use pt_text::markup::strip_markup;
use pt_text::normalize::clean;

fn cleaned(html: &str) -> String {
    clean(strip_markup(html).as_bytes(), 10_000).text
}

// R-896 (D-186): a space before `>` closes a numeric table.
#[test]
fn closing_table_tag_with_a_space_closes_a_numeric_table() {
    assert_eq!(
        cleaned("<p>a</p><table><tr><td>1 2 3</td></tr></table ><p>b</p>"),
        "a b"
    );
}

// R-896: a line feed and a tab before `>`, upper-case name.
#[test]
fn closing_table_tag_with_line_feed_and_tab_in_upper_case_closes_a_numeric_table() {
    assert_eq!(
        cleaned("<p>a</p><table><tr><td>1 2 3</td></tr></TABLE\n\t><p>b</p>"),
        "a b"
    );
}

// R-896: a script closes at `</script >`.
#[test]
fn closing_script_tag_with_a_space_closes_the_script() {
    assert_eq!(cleaned("a<script>x()</script >y"), "a y");
}

// R-896: a style closes at `</style` + line feed + `>`.
#[test]
fn closing_style_tag_with_a_line_feed_closes_the_style() {
    assert_eq!(cleaned("a<style>p{}</style\n>z"), "a z");
}

// R-896: a kept table closed with white space keeps its text.
#[test]
fn closing_table_tag_with_a_space_closes_a_kept_table() {
    assert_eq!(
        cleaned("a<table><tr><td>words only here</td></tr></table >b"),
        "a words only here b"
    );
}

// R-896: nested tables, each closed with white space; the numeric outer one is
// judged as a whole and dropped with its inner table.
#[test]
fn nested_tables_closed_with_white_space_are_matched_by_depth() {
    let html = "<p>x</p><table><tr><td><table><tr><td>x</td></tr></table ></td></tr>\
                <tr><td>1 2 3 4 5</td></tr></table >after";
    assert_eq!(cleaned(html), "x after");
}

// R-896: `</table x>` is not a closing tag; the table stays unclosed.
#[test]
fn closing_table_tag_with_an_attribute_does_not_close_the_table() {
    assert_eq!(cleaned("<table><tr><td>1 2 3</td></tr></table x>after"), "");
}

// R-896: `</tablet>` is not a closing tag.
#[test]
fn closing_tag_of_another_name_does_not_close_the_table() {
    assert_eq!(cleaned("<table><tr><td>1 2 3</td></tr></tablet>after"), "");
}

// R-896: `</ table>` (white space before the name) is not a closing tag.
#[test]
fn closing_tag_with_white_space_before_the_name_does_not_close_the_table() {
    assert_eq!(cleaned("<table><tr><td>1 2 3</td></tr></ table>after"), "");
}
