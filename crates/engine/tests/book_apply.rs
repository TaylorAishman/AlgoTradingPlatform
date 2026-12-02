use pt_core::money::{Money, Price};
use pt_core::types::{Fill, Side, Symbol};
use pt_engine::book::Book;
use pt_engine::error::EngineError;
use rust_decimal::Decimal;

fn dec(n: i64) -> Decimal {
    Decimal::from(n)
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).unwrap()
}

fn fill(side: Side, qty: u64, price: i64, cost: i64) -> Fill {
    Fill {
        symbol: sym("A"),
        side,
        qty,
        price: Price::new(dec(price)).unwrap(),
        cost: Money(dec(cost)),
    }
}

fn is_invalid(r: Result<(), EngineError>) -> bool {
    matches!(r, Err(EngineError::Invalid(_)))
}

// R-600
#[test]
fn apply_buy_with_cost_moves_cash_and_opens_position() {
    let mut book = Book::new(dec(10000));
    book.apply(&fill(Side::Buy, 10, 100, 1)).unwrap();
    assert_eq!(book.cash, dec(8999));
    assert_eq!(book.positions.get(&sym("A")), Some(&10));
    assert_eq!(book.positions.len(), 1);
}

// R-600
#[test]
fn apply_sell_to_flat_removes_the_position_entry() {
    let mut book = Book::new(dec(10000));
    book.apply(&fill(Side::Buy, 10, 100, 1)).unwrap();
    book.apply(&fill(Side::Sell, 10, 110, 1)).unwrap();
    assert_eq!(book.cash, dec(10098));
    assert!(book.positions.is_empty());
}

// R-600 edge: quantity 0 moves cash by the cost only
#[test]
fn apply_zero_quantity_moves_cash_by_cost_only() {
    let mut book = Book::new(dec(10000));
    book.apply(&fill(Side::Buy, 0, 100, 3)).unwrap();
    assert_eq!(book.cash, dec(9997));
}

// R-600
#[test]
fn apply_quantity_above_i64_is_invalid_and_leaves_book_unchanged() {
    let mut book = Book::new(dec(10000));
    let before = book.clone();
    let r = book.apply(&fill(Side::Buy, 9_223_372_036_854_775_808, 1, 0));
    assert!(is_invalid(r));
    assert_eq!(book, before);
}

// R-600
#[test]
fn apply_position_overflow_is_invalid_and_leaves_book_unchanged() {
    let mut book = Book::new(dec(10000));
    book.positions.insert(sym("A"), i64::MAX);
    let before = book.clone();
    let r = book.apply(&fill(Side::Buy, 1, 1, 0));
    assert!(is_invalid(r));
    assert_eq!(book, before);
}

// R-600
#[test]
fn apply_cash_overflow_is_invalid_and_leaves_book_unchanged() {
    let mut book = Book::new(Decimal::MIN);
    let before = book.clone();
    let r = book.apply(&fill(Side::Buy, 1, 1, 0));
    assert!(is_invalid(r));
    assert_eq!(book, before);
}
