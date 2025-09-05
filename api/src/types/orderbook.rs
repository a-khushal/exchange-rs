use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum MessageFromOrderbook {
    #[serde(rename = "DEPTH")]
    Depth(DepthPayload),
    #[serde(rename = "ORDER_PLACED")]
    OrderPlaced(OrderPlacedPayload),
    #[serde(rename = "ORDER_CANCELLED")]
    OrderCancelled(OrderCancelledPayload),
    #[serde(rename = "OPEN_ORDERS")]
    OpenOrders(Vec<OpenOrder>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepthPayload {
    pub market: String,
    pub bids: Vec<(String, String)>,
    pub asks: Vec<(String, String)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderPlacedPayload {
    pub order_id: String,
    pub executed_qty: u64,
    pub fills: Vec<Fill>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fill {
    pub price: String,
    pub qty: u64,
    pub trade_id: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderCancelledPayload {
    pub order_id: String,
    pub executed_qty: u64,
    pub remaining_qty: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenOrder {
    pub order_id: String,
    pub executed_qty: u64,
    pub price: String,
    pub quantity: String,
    pub side: Side,
    pub user_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Buy,
    Sell,
}

