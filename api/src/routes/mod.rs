pub mod order;
pub mod depth;

use actix_web::web;

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("api/v1/order")
            .service(order::create_order)
            .service(order::delete)
            .service(order::open_orders)
    );
    
    cfg.service(
        web::scope("api/v1/depth")
            .service(depth::get_depth)
    );
}

