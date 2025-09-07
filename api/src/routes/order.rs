use actix_web::{HttpResponse, Responder, delete, get, post, web};
use serde::Deserialize;

use crate::redis_manager::RedisManager;
use crate::types::{
    CancelOrderData, CreateOrderData, GetOpenOrdersData, MessageToEngine, Side as EngineSide,
};

#[derive(Deserialize)]
pub struct Order {
    pub market: String,
    pub price: String,
    pub quantity: String,
    pub side: Side,
    pub user_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Deserialize)]
pub struct CancelOrder {
    pub market: String,
    pub order_id: String,
}

#[derive(Deserialize)]
pub struct GetOpenOrdersQuery {
    user_id: String,
    market: String,
}

#[post("/")]
pub async fn create_order(payload: web::Json<Order>) -> impl Responder {
    let order = payload.into_inner();

    let engine_side = match order.side {
        Side::Buy => EngineSide::Buy,
        Side::Sell => EngineSide::Sell,
    };

    let msg = MessageToEngine::CreateOrder(CreateOrderData {
        market: order.market,
        price: order.price,
        quantity: order.quantity,
        side: engine_side,
        user_id: order.user_id,
    });

    let res = {
        let manager_mutex = RedisManager::get_instance();
        let mut manager = manager_mutex.lock().expect("redis mutex error");
        manager.send_and_await(msg)
    };

    match res {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(err) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": err.to_string(),
        })),
    }
}

#[delete("/")]
pub async fn delete(payload: web::Json<CancelOrder>) -> impl Responder {
    let order = payload.into_inner();
    let msg = MessageToEngine::CancelOrder(CancelOrderData {
        market: order.market,
        order_id: order.order_id,
    });

    let res = {
        let manager_mutex = RedisManager::get_instance();
        let mut manager = manager_mutex.lock().expect("redis mutex error");
        manager.send_and_await(msg)
    };

    match res {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(err) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": err.to_string(),
        })),
    }
}

#[get("/open")]
pub async fn open_orders(query: web::Query<GetOpenOrdersQuery>) -> impl Responder {
    let msg = MessageToEngine::GetOpenOrders(GetOpenOrdersData {
        user_id: query.user_id.clone(),
        market: query.market.clone(),
    });

    let res = {
        let manager_mutex = RedisManager::get_instance();
        let mut manager = manager_mutex.lock().expect("redis mutex error");
        manager.send_and_await(msg)
    };

    match res {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(err) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": err.to_string()
        })),
    }
}
