# MarketMaker

MarketMaker is a simulated trading exchange I’m building to practise backend development in Rust.

## Financial Concepts
I want to learn how limit orders form an order book, how bids and asks determine the spread, and how price-time priority decides which orders trade first. I’ll also explore how liquidity affects execution prices and why some orders fill only partially.

## Technologies

| Technology | What I want to practise |
| --- | --- |
| Rust | Managing ownership and concurrency in a matching engine |
| REST APIs | Submitting and cancelling orders, and querying the order book |
| Docker | Packaging and running the exchange in containers |
| Kubernetes | Deploying containers and managing restarts and scaling |
| Kafka | Publishing and replaying order and trade events |


# Rough Planned Architecture
![Architecture](docs/proposed_architecture.png)