use pt_core::money::{Money, Price};
use pt_core::types::{Fill, Positions, Side, Symbol};
use pt_engine::book::Book;
use rust_decimal::Decimal;

fn dec(n: i64) -> Decimal {
    Decimal::from(n)
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).unwrap()
}

fn zero_fill(side: Side, cost: i64) -> Fill {
    Fill {
        symbol: sym("A"),
        side,
        qty: 0,
        price: Price::new(dec(100)).unwrap(),
        cost: Money(dec(cost)),
    }
}

fn expected(entries: &[(&str, i64)]) -> Positions {
    entries.iter().map(|(s, q)| (sym(s), *q)).collect()
}

fn book_with(position: i64) -> Book {
    let mut book = Book::new(dec(10000));
    book.positions.insert(sym("A"), position);
    book
}

// R-647: buy of 0 from no position
#[test]
fn zero_buy_from_no_position_leaves_positions_empty() {
    let mut book = Book::new(dec(10000));
    book.apply(&zero_fill(Side::Buy, 3)).unwrap();
    assert_eq!(book.cash, dec(9997));
    assert_eq!(book.positions, Positions::new());
}

// R-647: sell of 0 on +10
#[test]
fn zero_sell_on_long_keeps_the_position() {
    let mut book = book_with(10);
    book.apply(&zero_fill(Side::Sell, 3)).unwrap();
    assert_eq!(book.cash, dec(9997));
    assert_eq!(book.positions, expected(&[("A", 10)]));
}

// R-647: buy of 0 on -4
#[test]
fn zero_buy_on_short_keeps_the_position() {
    let mut book = book_with(-4);
    book.apply(&zero_fill(Side::Buy, 0)).unwrap();
    assert_eq!(book.cash, dec(10000));
    assert_eq!(book.positions, expected(&[("A", -4)]));
}

// R-647 edge: a stored entry of 0 is removed
#[test]
fn zero_fill_removes_a_stored_entry_of_zero() {
    let mut book = book_with(0);
    book.apply(&zero_fill(Side::Buy, 2)).unwrap();
    assert_eq!(book.cash, dec(9998));
    assert_eq!(book.positions, Positions::new());
}

// R-647 edge: two fills of quantity 0 move cash by both costs
#[test]
fn two_zero_fills_in_a_row_move_cash_by_both_costs() {
    let mut book = book_with(10);
    book.apply(&zero_fill(Side::Buy, 3)).unwrap();
    book.apply(&zero_fill(Side::Sell, 2)).unwrap();
    assert_eq!(book.cash, dec(9995));
    assert_eq!(book.positions, expected(&[("A", 10)]));
}
