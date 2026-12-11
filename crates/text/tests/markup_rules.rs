use pt_text::markup::strip_markup;
use pt_text::normalize::clean;

fn cleaned(html: &str) -> String {
    clean(strip_markup(html).as_bytes(), 10_000).text
}

// R-897 (D-190): each case is (input, expected text after clean).
#[test]
fn strip_markup_keeps_the_as_built_rules_after_clean() {
    let cases: [(&str, &str); 15] = [
        ("<p>before</p><table", "before"),
        ("<p>before</p><table border=1", "before"),
        ("a<script>x()", "a"),
        ("a<script", "a"),
        ("a<style>p{}", "a"),
        ("a < b", "a"),
        ("a < b > c", "a c"),
        ("a &AMP; b", "a &AMP; b"),
        ("a&#39;b&#x27;c&#160;d&rsquo;e", "a'b&#x27;c&#160;d&rsquo;e"),
        ("<p>x</p><table></table>y", "x y"),
        (
            "<p>x</p><table><tr><td>Outer words kept here</td><td><table><tr><td>1 2 3</td></tr></table></td></tr></table>y",
            "x Outer words kept here y",
        ),
        ("<tablet>1 2 3</tablet>y", "1 2 3 y"),
        ("&lt;b&gt;bold&lt;/b&gt;", "<b>bold</b>"),
        ("a&amp;lt;b", "a&lt;b"),
        ("a<script>if (a < b) x()</script>y", "a y"),
    ];
    for (input, expected) in cases {
        assert_eq!(cleaned(input), expected, "input: {input}");
    }
}

// R-897: a script nested in a table cell is removed, the cell stays.
#[test]
fn strip_markup_removes_a_script_inside_a_table_cell() {
    assert_eq!(
        cleaned("<p>x</p><table><tr><td>1<script>abcdefghijklmnopqrstuvwxyz</script></td></tr></table>y"),
        "x 1 y"
    );
}

// R-897: without clean, &nbsp; decodes to U+00A0.
#[test]
fn strip_markup_decodes_nbsp_to_u00a0_without_clean() {
    assert_eq!(strip_markup("g&nbsp;h"), "g\u{a0}h");
}

// R-897: without clean, a tag leaves one space.
#[test]
fn strip_markup_replaces_a_tag_with_one_space_without_clean() {
    assert_eq!(strip_markup("a<br>b"), "a b");
}
