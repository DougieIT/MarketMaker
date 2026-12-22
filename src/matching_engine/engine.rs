

pub trait Matcher{

    // we work from the assumption all trades have already been fulfilled
    fn match_order();
}
impl Matcher for SimpleMatcher  {

    fn match_order(order : Order, orderbook : OrderBook){
        match order.side{
            Side::Bid => {
                simple_bid_match(order, orderbook)
            }
            Side::Ask => {

            }
        }    
    }
}


fn simple_bid_match(order : Order, orderbook : OrderBook){
    let best_ask = orderbook.best_ask();

    if order.pri
}

fn simple_ask_match(order : Order, orderbook : OrderBook){

}