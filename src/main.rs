use std::collections::BTreeMap;

use axum::{Json, Router, response::IntoResponse, routing::get, routing::post};
use serde_json::json;

use crate::orderbook::OrderBook;
mod orderbook;

#[tokio::main]
async fn main() {
    // build our application with a single route
    let app = Router::new()
    .route("/get_orderbook", get(get_orderbook))
    .route("/submit_order", post(submit_order))
    .route("/get_order", get(get_orderid));

    // listen globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001").await.unwrap();
    println!("Server started successfully at 0.0.0.0:3001");
    axum::serve(listener, app).await.unwrap();

    let mut orderbook = OrderBook{
        bids: BTreeMap::new(),
        asks : BTreeMap::new()
    };
}



async fn submit_order() -> impl IntoResponse {
    let json_response = json!({
        "status": "ok",
        "message": "Not implemented yet"
    });
    Json(json_response)
}

async fn get_orderbook() -> impl IntoResponse{
    let json_response = json!({
        "status": "ok",
        "message": "Not implemented yet"
    });
    Json(json_response)
}

async fn get_orderid() -> impl IntoResponse{
    let json_response = json!({
        "status": "ok",
        "message": "Not implemented yet"
    });
        Json(json_response)

}