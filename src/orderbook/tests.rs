use crate::orderbook::Side::{Ask, Bid};

use super::*;

#[test]
fn empty_orderbook_has_no_best(){
    let empty_book = BTreeOrderBook::default();
    assert!(empty_book.best_ask() == None);
    assert!(empty_book.best_bid() == None);
}

#[test]
fn get_best_sell_price(){
    let mut orderbook = BTreeOrderBook::default();

    orderbook.add_order(Order { order_id: ("first sell order".to_string()), quantity: (1), stock_id: ("stock_id".to_string()), price: (5), side: (Ask) });
    orderbook.add_order(Order { order_id: ("second sell order".to_string()), quantity: (1), stock_id: ("stock_id".to_string()), price: (4), side: (Ask) });

    let best_sell_price = orderbook.best_ask();

    assert!(best_sell_price == Some(4))
}

#[test]
fn get_best_buy_price(){
    let mut orderbook = BTreeOrderBook::default();
    
    orderbook.add_order(Order { order_id: ("first buy order".to_string()), quantity: (1), stock_id: ("stock_id".to_string()), price: (5), side: (Bid) });
    orderbook.add_order(Order { order_id: ("second_buy_order".to_string()), quantity: (1), stock_id: ("stock_id".to_string()), price: (4), side: (Bid) });

    let best_buy_price = orderbook.best_bid();
    assert!(best_buy_price == Some(5))
}

#[test]
fn order_is_removed_best_price_is_updated(){
    let mut orderbook = BTreeOrderBook::default();
    
    orderbook.add_order(Order { order_id: ("first buy order".to_string()), quantity: (1), stock_id: ("stock_id".to_string()), price: (5), side: (Bid) });
    orderbook.add_order(Order { order_id: ("second_buy_order".to_string()), quantity: (1), stock_id: ("stock_id".to_string()), price: (4), side: (Bid) });

    orderbook.cancel_order("second_buy_order".to_string());

    assert!(orderbook.best_bid() == Some(5))
}

fn test_order(id: &str, price: Price, side: Side) -> Order {
    Order {
        order_id: id.to_string(),
        quantity: 1,
        stock_id: "stock_id".to_string(),
        price,
        side,
    }
}

#[test]
fn duplicate_id_on_opposite_side_keeps_original_order() {
    let mut book = BTreeOrderBook::default();
    book.add_order(test_order("A", 5, Bid));
    book.add_order(test_order("A", 7, Ask));

    assert_eq!(book.best_bid(), Some(5));
    assert_eq!(book.best_ask(), None);

    book.cancel_order("A".to_string());
    assert_eq!(book.best_bid(), None);
}

#[test]
fn cancelling_middle_order_preserves_fifo_at_same_price() {
    let mut book = BTreeOrderBook::default();
    for id in ["C", "B", "A"] {
        book.add_order(test_order(id, 5, Bid));
    }

    book.cancel_order("B".to_string());

    let ids: Vec<_> = book.bids[&5].iter().map(|order| order.order_id.as_str()).collect();
    assert_eq!(ids, ["C", "A"]);
    assert!(!book.order_index.contains_key("B"));
}

#[test]
fn cancelling_best_bid_reveals_next_highest_price() {
    let mut book = BTreeOrderBook::default();
    book.add_order(test_order("A", 5, Bid));
    book.add_order(test_order("B", 4, Bid));

    book.cancel_order("A".to_string());

    assert_eq!(book.best_bid(), Some(4));
}

#[test]
fn cancelling_last_ask_clears_level_and_frees_id() {
    let mut book = BTreeOrderBook::default();
    book.add_order(test_order("A", 6, Ask));

    book.cancel_order("A".to_string());
    assert_eq!(book.best_ask(), None);

    book.add_order(test_order("A", 7, Ask));
    assert_eq!(book.best_ask(), Some(7));
}

#[test]
fn cancelling_unknown_id_leaves_both_sides_unchanged() {
    let mut book = BTreeOrderBook::default();
    book.add_order(test_order("A", 5, Bid));
    book.add_order(test_order("B", 6, Ask));

    book.cancel_order("unknown".to_string());

    assert_eq!(book.best_bid(), Some(5));
    assert_eq!(book.best_ask(), Some(6));
    assert_eq!(book.order_index.len(), 2);
}
