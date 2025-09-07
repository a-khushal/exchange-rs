use actix_web::{HttpResponse, Responder, get, web};
use serde::Deserialize;

use crate::redis_manager::RedisManager;
use crate::types::{GetDepthData, MessageToEngine};

#[derive(Deserialize)]
pub struct GetDepthQuery {
    symbol: String,
}

#[get("/")]
pub async fn get_depth(query: web::Query<GetDepthQuery>) -> impl Responder {
    let msg = MessageToEngine::GetDepth(GetDepthData {
        market: query.symbol.clone(),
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
