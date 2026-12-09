use chrono::{DateTime, NaiveDate, Utc};
use pt_core::types::Symbol;
use pt_core::view::{AdjBar, FeatureName, FeaturePoint, HistoryView, MemoryView};

// ST-28: f64 values compare within this tolerance.
const TOL: f64 = 1e-9;

fn d(month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2024, month, day).unwrap()
}

fn spy() -> Symbol {
    Symbol::new("SPY").unwrap()
}

fn bar(date: NaiveDate, close: f64) -> AdjBar {
    AdjBar {
        date,
        open: close + 0.1,
        high: close + 0.2,
        low: close - 0.3,
        close,
        volume: 1000.0,
    }
}

fn bars_view() -> MemoryView {
    let mut v = MemoryView::new();
    v.push_adj_bar(&spy(), bar(d(1, 2), 10.0));
    v.push_adj_bar(&spy(), bar(d(1, 3), 11.0));
    v.push_adj_bar(&spy(), bar(d(1, 4), 12.0));
    v
}

fn dates(bars: &[AdjBar]) -> Vec<NaiveDate> {
    bars.iter().map(|b| b.date).collect()
}

// R-672: bars on or before asof, oldest first.
#[test]
fn adj_bars_on_or_before_asof_oldest_first() {
    let got = bars_view().adj_bars(&spy(), d(1, 3), 5);
    assert_eq!(dates(&got), vec![d(1, 2), d(1, 3)]);
    assert_eq!(got[1], bar(d(1, 3), 11.0));
}

// R-672: max keeps the newest.
#[test]
fn adj_bars_max_keeps_newest() {
    let got = bars_view().adj_bars(&spy(), d(1, 3), 1);
    assert_eq!(dates(&got), vec![d(1, 3)]);
}

// R-672 edge: max above the count returns all.
#[test]
fn adj_bars_max_above_count_returns_all() {
    let got = bars_view().adj_bars(&spy(), d(1, 4), 100);
    assert_eq!(dates(&got), vec![d(1, 2), d(1, 3), d(1, 4)]);
}

// R-672: a second push for the same date replaces the first.
#[test]
fn adj_bars_second_push_replaces() {
    let mut v = bars_view();
    v.push_adj_bar(&spy(), bar(d(1, 3), 9.0));
    let got = v.adj_bars(&spy(), d(1, 3), 5);
    assert_eq!(got.len(), 2);
    assert!((got[1].close - 9.0).abs() < TOL);
}

// R-672: unknown symbol and max 0 give empty lists.
#[test]
fn adj_bars_unknown_symbol_and_zero_max_are_empty() {
    let v = bars_view();
    assert!(v
        .adj_bars(&Symbol::new("QQQ").unwrap(), d(1, 3), 5)
        .is_empty());
    assert!(v.adj_bars(&spy(), d(1, 3), 0).is_empty());
}

// R-672 edge: a NaN close is stored and returned as is.
#[test]
fn adj_bars_nan_close_returned_as_is() {
    let mut v = MemoryView::new();
    v.push_adj_bar(&spy(), bar(d(1, 2), f64::NAN));
    let got = v.adj_bars(&spy(), d(1, 2), 5);
    assert_eq!(got.len(), 1);
    assert!(got[0].close.is_nan());
}

fn t(s: &str) -> DateTime<Utc> {
    s.parse().unwrap()
}

fn point(value: f64, at: &str) -> FeaturePoint {
    FeaturePoint {
        value,
        period: "2023Q4".to_string(),
        available_at: t(at),
    }
}

fn gpa() -> FeatureName {
    FeatureName::new("gpa").unwrap()
}

fn feature_view() -> MemoryView {
    let mut v = MemoryView::new();
    v.push_feature(&spy(), &gpa(), point(1.0, "2024-03-01T10:00:00Z"));
    v.push_feature(&spy(), &gpa(), point(2.0, "2024-03-01T12:00:00Z"));
    v
}

// R-673: the point at the instant itself is not returned; the earlier one is.
#[test]
fn feature_equal_instant_not_returned() {
    let got = feature_view().feature(&spy(), &gpa(), t("2024-03-01T12:00:00Z"));
    assert_eq!(got, Some(point(1.0, "2024-03-01T10:00:00Z")));
}

// R-673: one second later the newer point is returned.
#[test]
fn feature_one_second_after_returns_newer() {
    let got = feature_view().feature(&spy(), &gpa(), t("2024-03-01T12:00:01Z"));
    assert_eq!(got, Some(point(2.0, "2024-03-01T12:00:00Z")));
}

// R-673: before the first point gives None.
#[test]
fn feature_before_first_point_is_none() {
    let got = feature_view().feature(&spy(), &gpa(), t("2024-03-01T10:00:00Z"));
    assert_eq!(got, None);
}

// R-673: another name, and an unknown symbol, give None.
#[test]
fn feature_other_name_or_symbol_is_none() {
    let v = feature_view();
    let other = FeatureName::new("sim_cosine").unwrap();
    assert_eq!(v.feature(&spy(), &other, t("2024-03-02T00:00:00Z")), None);
    assert_eq!(
        v.feature(
            &Symbol::new("QQQ").unwrap(),
            &gpa(),
            t("2024-03-02T00:00:00Z")
        ),
        None
    );
}

// R-673 edge: two points of one instant, the later push wins.
#[test]
fn feature_same_instant_later_push_wins() {
    let mut v = MemoryView::new();
    v.push_feature(&spy(), &gpa(), point(1.0, "2024-03-01T10:00:00Z"));
    v.push_feature(&spy(), &gpa(), point(5.0, "2024-03-01T10:00:00Z"));
    let got = v.feature(&spy(), &gpa(), t("2024-03-01T10:00:01Z"));
    assert_eq!(got, Some(point(5.0, "2024-03-01T10:00:00Z")));
}
