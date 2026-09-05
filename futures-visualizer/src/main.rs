#![warn(missing_docs)]

//! Futures visualizer with live updating order book

use info::Info;
use order_book::*;

const SYMBOL: &str = "PERP_ETH_USDT";

pub mod api_client;
pub mod order_book;

fn main() {
    // NOTE: depth=50 seems to be the minimum allowed depth
    let (reader, rx) = api_client::subscribe_order_book_updates(0, SYMBOL, 50)
        .expect("failed to subscribe to order book updates");

    let snapshot =
        api_client::get_order_book_snapshot(SYMBOL, 5).expect("failed to get order book snapshot");

    println!("------------- Futures Visualizer -------------\n");
    OrderBook::info();
    println!();
    OrderMap::info();
    println!();
    Order::info();

    println!("\n----------------- Order Book -----------------\n");
    let mut order_book = OrderBook::from_snapshot(snapshot.data.bids, snapshot.data.asks);
    println!("{order_book}");

    let mut timestamp = None;
    while let Ok(update) = rx.recv() {
        if timestamp.is_none() && update.timestamp >= snapshot.timestamp
            || timestamp == Some(update.prev_timestamp)
        {
            timestamp = Some(update.timestamp);
            order_book.update(update.bids, update.asks);
            println!("{order_book}");
        } else {
            eprintln!("WARNING: rejected update {:?}", update);
        }
    }

    reader
        .join()
        .expect("data acquisition thread panicked")
        .expect("error during data acquisition");
}
