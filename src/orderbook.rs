use std::collections::{BTreeMap, VecDeque};

type Price = u64;
type StockId = String;
type Quantity = u64;
type OrderID = String;

type PriceLevel = VecDeque<Order>;

pub struct Order{
    orderId: OrderID,
    quantity: Quantity,
    stockId : StockId,
    price : Price,
}

pub struct OrderBook{
    pub bids:  BTreeMap<Price, PriceLevel>,
    pub asks: BTreeMap<Price, PriceLevel>
}