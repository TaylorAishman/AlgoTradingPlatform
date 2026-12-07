use chrono::{DateTime, NaiveDate, Utc};
use pt_core::error::CoreError;
use pt_core::types::Symbol;
use pt_core::view::{FeatureName, HistoryView};

/// Implements only the one required method.
struct OnlyCloses;

impl HistoryView for OnlyCloses {
    fn adj_closes(&self, _s: &Symbol, _asof: NaiveDate, _max: usize) -> Vec<(NaiveDate, f64)> {
        vec![(NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(), 1.0)]
    }
}

fn name_text(s: &str) -> Result<String, CoreError> {
    FeatureName::new(s).map(|n| n.as_str().to_string())
}

// R-670: a type with only adj_closes is a HistoryView; defaults are empty and None.
#[test]
fn history_view_defaults_are_empty_and_none() {
    let v: &dyn HistoryView = &OnlyCloses;
    let spy = Symbol::new("SPY").unwrap();
    let day = NaiveDate::from_ymd_opt(2024, 1, 3).unwrap();
    assert_eq!(v.adj_bars(&spy, day, 5).len(), 0);
    let gpa = FeatureName::new("gpa").unwrap();
    for at in [
        "2024-03-01T12:00:00Z",
        "1970-01-01T00:00:00Z",
        "2100-01-01T00:00:00Z",
    ] {
        let at: DateTime<Utc> = at.parse().unwrap();
        assert!(v.feature(&spy, &gpa, at).is_none());
    }
}

// R-671: accepted names round-trip through as_str.
#[test]
fn feature_name_accepts_valid_names() {
    assert_eq!(name_text("gpa"), Ok("gpa".to_string()));
    assert_eq!(name_text("sim_cosine"), Ok("sim_cosine".to_string()));
    let forty = "a".repeat(40);
    assert_eq!(name_text(&forty), Ok(forty));
    assert_eq!(name_text("a0_9"), Ok("a0_9".to_string()));
}

// R-671: refused names give InvalidFeatureName with the input in the text.
#[test]
fn feature_name_refuses_invalid_names() {
    let forty_one = "a".repeat(41);
    for bad in ["", "Gpa", "a b", "é", forty_one.as_str()] {
        let err = name_text(bad).unwrap_err();
        assert_eq!(err, CoreError::InvalidFeatureName(bad.to_string()));
        assert_eq!(err.to_string(), format!("invalid feature name: {bad}"));
    }
}
