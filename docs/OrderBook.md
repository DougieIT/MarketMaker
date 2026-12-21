# Business Context

An orderbook is a real-time record of outstanding buy and sell orders for a particular financial instrument.

There is a seperate order book for each instrument.

It facilitates price discovery as an equilibrium is achieved between the buy and sell orders.

## Orderbook Example

| Priority | Bid Price ↓ | Bid Quantity | | Ask Price ↑ | Ask Quantity |
|---:|---:|---:|:---:|---:|---:|
| 1  | **£150.00** | 100 | │ | **£150.10** | 200 |
| 2 | £149.95 | 250 | │ | £150.15 | 150 |
| 3 | £149.90 | 300 | │ | £150.20 | 400 |
| 4 | £149.85 | 500 | │ | £150.25 | 100 |
| 5 | £149.80 | 120 | │ | | |
| 6 | £149.75 | 350 | │ | | |

# The Two Sides
- Bids: ordered highest price first
- Asks: ordered lowest price first

The bid-ask spread is the difference between the highest price a buyer is willing to pay and the lowest price a seller is willing to accept.

The market maker typically keeps the spread.

Example:
```
- Offers to buy at £99.95.
- Offers to sell at £100.05.
If both orders execute, the market maker captures £0.10 per share before fees and other costs.
```

# Implementation Details

## Operational Execution of Orders.

```
Bids
├── £150.00 (100 shares)
│   ├── Order A — 40 shares
│   ├── Order B — 35 shares
│   └── Order C — 25 shares
└── £149.95 (250 shares)
    ├── Order D — 100 shares
    └── Order E — 150 shares
```
### 1. Partial Execution.
If we have an 


### 2. Price-time Priority
When multiple orders exist at the same price, then we need to the earliest yet.


# Phase 1 Implementation
| Operation | Time complexity |
|---|---|
| `add_order()` | O(N + log P + K) |
| `cancel_order()` | O(N + log P + K) |
| `best_bid()` | O(log P) |
| `best_ask()` | O(log P) |
| Find order location | O(N) |
| Initialise order book | O(1) |