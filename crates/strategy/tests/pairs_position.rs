//! R-813: pair_position opens beyond the entry band, closes on return to the
//! formation mean, and may open again (S169-C065, S169-C067, S169-C068,
//! S169-R084, D-147).

use pt_strategy::pairs::pair_position;

fn pos(spreads: &[f64]) -> i8 {
    pair_position(spreads, 0.0, 1.0, 2.0)
}

#[test]
fn open_position_persists_while_spread_stays_on_the_same_side() {
    assert_eq!(pos(&[0.5, 2.1, 1.0, 0.2]), 1);
}

#[test]
fn position_closes_when_spread_crosses_the_mean() {
    assert_eq!(pos(&[0.5, 2.1, 1.0, -0.1]), 0);
}

#[test]
fn spread_exactly_at_entry_band_does_not_open() {
    assert_eq!(pos(&[2.0]), 0);
}

#[test]
fn negative_excursion_opens_negative_position() {
    assert_eq!(pos(&[-2.5, -1.0]), -1);
}

#[test]
fn position_may_open_again_after_closing() {
    assert_eq!(pos(&[2.5, -0.1, -2.6]), -1);
}

#[test]
fn spread_returning_exactly_to_the_mean_closes() {
    assert_eq!(pos(&[2.5, 0.0]), 0);
}

#[test]
fn empty_spreads_give_no_position() {
    assert_eq!(pos(&[]), 0);
}

#[test]
fn zero_standard_deviation_gives_no_position() {
    assert_eq!(pair_position(&[5.0, -5.0, 9.0], 0.0, 0.0, 2.0), 0);
}
