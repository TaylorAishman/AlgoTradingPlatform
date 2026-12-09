//! D65, R-716 (Arch 6.3 "Repository types", D-170): the store text of each record kind.

use pt_store::pit::RecordKind;

const KINDS: [(RecordKind, &str); 6] = [
    (RecordKind::Observation, "observation"),
    (RecordKind::Filing, "filing"),
    (RecordKind::Fundamental, "fundamental"),
    (RecordKind::Headline, "headline"),
    (RecordKind::Event, "event"),
    (RecordKind::Document, "document"),
];

#[test]
fn as_str_is_the_lower_case_kind_name() {
    let texts: Vec<&str> = KINDS.iter().map(|(k, _)| k.as_str()).collect();
    let want: Vec<&str> = KINDS.iter().map(|(_, t)| *t).collect();
    assert_eq!(texts, want);
}

#[test]
fn parse_returns_the_kind_of_each_store_text() {
    let got: Vec<Option<RecordKind>> = KINDS.iter().map(|(_, t)| RecordKind::parse(t)).collect();
    let want: Vec<Option<RecordKind>> = KINDS.iter().map(|(k, _)| Some(*k)).collect();
    assert_eq!(got, want);
}

#[test]
fn parse_of_any_other_text_is_none() {
    let others = [
        "",
        "Headline",
        "HEADLINE",
        "headlines",
        " headline",
        "headline ",
        "news",
        "record",
    ];
    let got: Vec<Option<RecordKind>> = others.iter().map(|t| RecordKind::parse(t)).collect();
    assert_eq!(got, vec![None; others.len()]);
}
