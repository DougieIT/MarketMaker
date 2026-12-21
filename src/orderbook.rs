use std::collections::{BTreeMap, HashMap, VecDeque};

type Price = u64;
type StockId = String;
type Quantity = u64;
type OrderID = String;

#[derive(Clone, Copy)]
enum Side {
    Bid,
    Ask
}
type PriceLevel = VecDeque<Order>;

pub struct Order{
    order_id: OrderID,
    quantity: Quantity,
    stock_id : StockId,
    price : Price,
    side : Side
}

struct OrderLocation{
    price : u64,
    side : Side,
}

// Use interface to allow us to experiment with different data structures
// implementations with different time complexities for common operations
pub trait OrderBook {
    fn add_order(&mut self, order: Order);
    fn cancel_order(&mut self, order_id:String);
    fn best_ask(&self) -> Option<u64>;
    fn best_bid(&self) -> Option<u64>;
}

#[derive(Default)]
pub struct BTreeOrderBook{
    pub bids:  BTreeMap<Price, PriceLevel>,
    pub asks: BTreeMap<Price, PriceLevel>,
    order_index : HashMap<OrderID, OrderLocation>
}

impl OrderBook for BTreeOrderBook{
    fn add_order(&mut self, order: Order) {
        if self.order_index.contains_key(&order.order_id) {
            return;
        }

        self.order_index.insert(
            order.order_id.clone(),
            OrderLocation {
                price: order.price,
                side: order.side,
            },
        );

        let book = match order.side {
            Side::Bid => &mut self.bids,
            Side::Ask => &mut self.asks,
        };

        book.entry(order.price).or_default().push_back(order);
    }

    fn cancel_order(&mut self, order_id:String) {
        if let Some(order_location) = self.order_index.remove(&order_id) {

            match &order_location.side {
                Side::Bid => {
                    if let Some(v) = self.bids.get_mut(&order_location.price) {
                        if let Some(index) = v.iter().position(|o| o.order_id == order_id) {
                            v.remove(index);
                        }
                        if v.is_empty() {
                            self.bids.remove(&order_location.price);
                        }
                    }
                },
                Side::Ask => {
                    if let Some(v) = self.asks.get_mut(&order_location.price) {
                        if let Some(index) = v.iter().position(|o| o.order_id == order_id) {
                            v.remove(index);
                        }
                        if v.is_empty() {
                            self.asks.remove(&order_location.price);
                        }
                    }
                }
            }
        }
    }

    fn best_ask(&self) -> Option<u64> {
        self.asks.first_key_value().map(|(price, _)| *price)
    }
    fn best_bid(&self) -> Option<u64> {
        self.bids.last_key_value().map(|(price, _) | *price)
    }
}

#[cfg(test)]
mod tests;

// TESTING
// insert lowest price works ask
// insert highest price works bid
// duplicate order_id
// FIFO time ordering