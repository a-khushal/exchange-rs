use serde::{Deserialize, Serialize};
use super::orderbook::{Side};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum MessageToEngine {
    #[serde(rename = "CREATE_ORDER")]
    CreateOrder(CreateOrderData),
    #[serde(rename = "CANCEL_ORDER")]
    CancelOrder(CancelOrderData),
    #[serde(rename = "ON_RAMP")]
    OnRamp(OnRampData),
    #[serde(rename = "GET_DEPTH")]
    GetDepth(GetDepthData),
    #[serde(rename = "GET_OPEN_ORDERS")]
    GetOpenOrders(GetOpenOrdersData),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateOrderData {
    pub market: String,
    pub price: String,
    pub quantity: String,
    pub side: Side,
    #[serde(rename = "userId")]
    pub user_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelOrderData {
    pub order_id: String,
    pub market: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnRampData {
    pub amount: String,
    #[serde(rename = "userId")]
    pub user_id: String,
    #[serde(rename = "txnId")]
    pub txn_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetDepthData {
    pub market: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetOpenOrdersData {
    #[serde(rename = "userId")]
    pub user_id: String,
    pub market: String,
}

