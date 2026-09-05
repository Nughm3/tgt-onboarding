//! Functions for interacting with the Woo X API

use std::{sync::mpsc, thread};

use thiserror::Error;
use tungstenite::Message;

use crate::api_client::schema::{SnapshotResponse, UpdateData, UpdateRequest, UpdateResponse};

const SNAPSHOT_API_URL: &str = "https://api.woox.io/v3/public/orderbook";
const UPDATE_WS_URL: &str = "wss://wss.woox.io/v3/public";

/// Error encountered by API client
#[derive(Debug, Error)]
pub enum ApiError {
    /// HTTP request failed
    #[error("request failed: {0}")]
    RequestFailed(#[from] ureq::Error),
    /// WebSocket request failed
    #[error("websocket error: {0}")]
    WebsocketError(#[from] tungstenite::Error),
    /// Exchange internal error when retrieving order book snapshot
    #[error("failed to get order book snapshot")]
    SnapshotFailed,
    /// JSON response deserialization error
    #[error("failed to deserialize response: {0}")]
    SerdeError(#[from] serde_json::Error),
    /// Receiver disconnected
    #[error("receiver disconnected: {0}")]
    ReceiverDisconnected(#[from] mpsc::SendError<UpdateData>),
}

/// Retrieve order book snapshot
pub fn get_order_book_snapshot(symbol: &str, max_level: u64) -> Result<SnapshotResponse, ApiError> {
    let mut response = ureq::get(SNAPSHOT_API_URL)
        .query_pairs([("symbol", symbol), ("maxLevel", &max_level.to_string())])
        .call()?;
    let snapshot: SnapshotResponse = response.body_mut().read_json()?;
    if snapshot.success {
        Ok(snapshot)
    } else {
        Err(ApiError::SnapshotFailed)
    }
}

/// Handle for WebSocket reader thread
pub type ReaderHandle = thread::JoinHandle<Result<(), ApiError>>;

/// Receiver for order book updates
pub type Receiver = mpsc::Receiver<UpdateData>;

/// Subscribe to order book updates over WebSocket
pub fn subscribe_order_book_updates(
    id: u64,
    symbol: &str,
    depth: u64,
) -> Result<(ReaderHandle, Receiver), ApiError> {
    let (tx, rx) = mpsc::channel();

    let (mut ws, _) = tungstenite::connect(UPDATE_WS_URL)?;

    let update_request = UpdateRequest::new(id, symbol, depth);
    let update_message = serde_json::to_string(&update_request)?;
    ws.send(Message::Text(update_message.into()))?;

    let handle = thread::spawn(move || {
        loop {
            let message = ws.read().and_then(|msg| msg.into_text())?;
            if let Ok(update) = serde_json::from_str::<UpdateResponse>(&message) {
                tx.send(update.data)?;
            }
        }
    });

    Ok((handle, rx))
}

pub mod schema {
    //! Data types and serialization helpers used by API client

    use serde::{Deserialize, Deserializer, Serialize};

    use crate::order_book::Order;

    /// Snapshot response
    #[derive(Debug, Deserialize)]
    pub struct SnapshotResponse {
        /// Whether the request succeeded
        pub success: bool,
        /// Timestamp of the snapshot
        pub timestamp: u64,
        /// Order book data
        pub data: SnapshotData,
    }

    /// Order book snapshot data
    #[derive(Debug, Deserialize)]
    pub struct SnapshotData {
        /// Bid data
        pub bids: Vec<Order>,
        /// Ask data
        pub asks: Vec<Order>,
    }

    /// Update request initially sent over WebSocket
    #[derive(Debug, Serialize)]
    pub struct UpdateRequest {
        /// ID of request
        pub id: u64,
        /// Subscription command
        pub cmd: String,
        /// Parameters
        pub params: Vec<String>,
    }

    /// Update response
    #[derive(Debug, Deserialize)]
    pub struct UpdateResponse {
        /// Order book data
        pub data: UpdateData,
    }

    /// Order book update data
    #[derive(Debug, Deserialize)]
    pub struct UpdateData {
        /// Timestamp of the update
        #[serde(rename = "ts")]
        pub timestamp: u64,
        /// Previous update timestamp
        #[serde(rename = "prevTs")]
        pub prev_timestamp: u64,
        /// Bid data
        #[serde(deserialize_with = "deserialize_order_from_pair_vec")]
        pub bids: Vec<Order>,
        /// Ask data
        #[serde(deserialize_with = "deserialize_order_from_pair_vec")]
        pub asks: Vec<Order>,
    }

    impl UpdateRequest {
        /// Create a new update request
        pub fn new(id: u64, symbol: &str, depth: u64) -> Self {
            UpdateRequest {
                id,
                cmd: String::from("SUBSCRIBE"),
                params: vec![format!("orderbookupdate@{symbol}@{depth}")],
            }
        }
    }

    fn deserialize_order_from_pair_vec<'de, D: Deserializer<'de>>(
        de: D,
    ) -> Result<Vec<Order>, D::Error> {
        let v = Vec::<Vec<String>>::deserialize(de)?;
        v.into_iter()
            .map(|p| {
                if let [price, quantity] = p.as_slice() {
                    let price = price.parse().map_err(serde::de::Error::custom)?;
                    let quantity = quantity.parse().map_err(serde::de::Error::custom)?;
                    Ok(Order::new(price, quantity))
                } else {
                    Err(serde::de::Error::custom(
                        "expected pair of price and quantity",
                    ))
                }
            })
            .collect()
    }
}
