pub mod order;

use actix_web::web;

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("api/v1/order")
            .service(order::create_order)
            .service(order::delete)
            .service(order::open_orders)
    );
}

