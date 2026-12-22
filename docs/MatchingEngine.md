
The matching engine is the central component of a trading exchange responsible for matching buy and sell orders, executing trades, and maintaining the order book. The matching engine generates trades by matching compatible buy and sell orders.

The order book is a collection of all outstanding buy and sell orders for a particular financial instrument.

For a limit order, a match is possible when:
- A buy order's price is greater than or equal to the best ask.
- A sell order's price is less than or equal to the best bid.

It is responsible for enforcing priority.

The order is a concept in the matching engine.

## Order States
| State | Description |
|---|---|
| Accepted | The engine has accepted the order for processing. |
| Rejected | The order violates an applicable rule. |
| Resting | The order is waiting in the order book. |
| Partially Filled | Some of the requested quantity has been executed. |
| Filled | The entire requested quantity has been executed. |
| Cancelled | The outstanding quantity has been cancelled. |
| Expired | The order's validity period has ended. |


## Order Types
There are four different order types. But we will only support `Limit` order types which only executes when it can be matching with a certain transaction price or better.

## Order TTL
Again there are several order TTLs. We will implement only `GTC` (good till cancelled).


## Event Generation

```
OrderAccepted
OrderRejected
OrderAdded
OrderCancelled
OrderPartiallyFilled
OrderFilled
TradeExecuted
```
Which are consumed by downstream components.


## Paralellism
We are going to partition the exchange by instrument. In the first phase of implementation we will only operate using one instrument.

We are relying on the assumption that when each new event comes in, all possible trades have already been made.

This invariant must hold
`[BestBid < BestAsk]`

Multiple threads can submit to the command queue, but only one worker can from consume from it at a time.

A `Multiple Producer, Single Consumer (MPSC)` architecture.

We will introduce a command queue which will allow for:
- Sequencing
- Buffering
- History