//! Representation of an order book

use std::{collections::BTreeMap, fmt};

use info_derive::Info;
use ordered_float::OrderedFloat;
use serde::{Deserialize, Deserializer, Serialize};

const QUANTITY_WIDTH: usize = 10;
const PRICE_WIDTH: usize = 10;
const ORDER_WIDTH: usize = QUANTITY_WIDTH + 1 + PRICE_WIDTH;

/// An order with price and quantity
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Info)]
pub struct Order {
    #[serde(deserialize_with = "deserialize_f64_from_str")]
    price: f64,
    #[serde(deserialize_with = "deserialize_f64_from_str")]
    quantity: f64,
}

impl Order {
    /// Create a new order
    pub fn new(price: f64, quantity: f64) -> Self {
        Order { price, quantity }
    }

    /// Get order price
    pub fn price(&self) -> f64 {
        self.price
    }

    /// Get order quantity
    pub fn quantity(&self) -> f64 {
        self.quantity
    }
}

/// Order book
#[derive(Debug, Info)]
pub struct OrderBook {
    bids: OrderMap,
    asks: OrderMap,
}

impl OrderBook {
    /// Create new order book from snapshot
    pub fn from_snapshot(
        bids: impl IntoIterator<Item = Order>,
        asks: impl IntoIterator<Item = Order>,
    ) -> Self {
        OrderBook {
            bids: OrderMap::new(bids),
            asks: OrderMap::new(asks),
        }
    }

    /// Update order book
    pub fn update(
        &mut self,
        bids: impl IntoIterator<Item = Order>,
        asks: impl IntoIterator<Item = Order>,
    ) {
        for bid in bids {
            self.bids.add_order(bid);
        }
        for ask in asks {
            self.asks.add_order(ask);
        }
    }

    /// Retrieve bids from highest to lowest price
    pub fn bids(&self) -> impl Iterator<Item = Order> {
        self.bids
            .price_levels
            .iter()
            .map(|(price, quantity)| Order::new(price.into_inner(), *quantity))
            .rev()
    }

    /// Retrieve asks from lowest to highest price
    pub fn asks(&self) -> impl Iterator<Item = Order> {
        self.asks
            .price_levels
            .iter()
            .map(|(price, quantity)| Order::new(price.into_inner(), *quantity))
    }
}

/// Order map of price levels
#[derive(Debug, Info)]
pub struct OrderMap {
    price_levels: BTreeMap<OrderedFloat<f64>, f64>,
}

impl OrderMap {
    /// Create a new order map
    pub fn new(orders: impl IntoIterator<Item = Order>) -> Self {
        OrderMap {
            price_levels: BTreeMap::from_iter(
                orders
                    .into_iter()
                    .map(|order| (OrderedFloat::from(order.price()), order.quantity())),
            ),
        }
    }

    /// Add an order to this order map
    pub fn add_order(&mut self, order: Order) {
        let price = OrderedFloat::from(order.price());
        if order.quantity() == 0.0 {
            self.price_levels.remove(&price);
        } else {
            self.price_levels.insert(price, order.quantity());
        }
    }
}

impl fmt::Display for Order {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:qw$.2} {:>pw$}",
            self.quantity(),
            format!("${:.2}", self.price()),
            qw = QUANTITY_WIDTH,
            pw = PRICE_WIDTH,
        )
    }
}

impl fmt::Display for OrderBook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{:^w$} | {:^w$}", "BIDS", "ASKS", w = ORDER_WIDTH)?;

        let mut bids = self.bids();
        let mut asks = self.asks();

        for _ in 0..5 {
            let (bid, ask) = (bids.next(), asks.next());
            match bid {
                Some(bid) => write!(f, "{bid}")?,
                None => write!(f, "{:^w$}", "<no data>", w = ORDER_WIDTH)?,
            }
            write!(f, " | ")?;
            match ask {
                Some(ask) => write!(f, "{ask}")?,
                None => write!(f, "{:^w$}", "<no data>", w = ORDER_WIDTH)?,
            }
            writeln!(f)?;
        }

        Ok(())
    }
}

fn deserialize_f64_from_str<'de, D: Deserializer<'de>>(de: D) -> Result<f64, D::Error> {
    let s = String::deserialize(de)?;
    s.parse().map_err(serde::de::Error::custom)
}
