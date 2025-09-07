use crate::types::{MessageFromOrderbook, MessageToEngine};
use once_cell::sync::Lazy;
use redis::{Client, Commands, RedisResult};
use std::sync::Mutex;
use uuid::Uuid;

pub struct RedisManager {
    client: Client,
    publisher: Client,
}

impl RedisManager {
    pub fn new() -> RedisResult<Self> {
        let client = Client::open("redis://127.0.0.1")?;
        let publisher = Client::open("redis://127.0.0.1/")?;
        Ok(Self { client, publisher })
    }

    pub fn get_instance() -> &'static Mutex<RedisManager> {
        static INSTANCE: Lazy<Mutex<RedisManager>> = Lazy::new(|| {
            let manager = RedisManager::new().expect("Failed to init RedisManager");
            Mutex::new(manager)
        });
        &INSTANCE
    }

    pub fn send_and_await(
        &mut self,
        message: MessageToEngine,
    ) -> RedisResult<MessageFromOrderbook> {
        let id = Uuid::new_v4().to_string();

        let mut sub_conn = self.client.get_connection()?;
        let mut pubsub = sub_conn.as_pubsub();
        pubsub.subscribe(&id)?;

        let payload = serde_json::to_string(&serde_json::json!({
            "clientId": id,
            "message": message
        }))
        .map_err(|e| {
            redis::RedisError::from((redis::ErrorKind::TypeError, "json serialize", e.to_string()))
        })?;

        let mut pub_conn = self.publisher.get_connection()?;
        let _: usize = pub_conn.lpush("messages", payload)?;

        let msg = pubsub.get_message()?;
        let payload: String = msg.get_payload()?;
        let parsed: MessageFromOrderbook = serde_json::from_str(&payload).map_err(|e| {
            redis::RedisError::from((redis::ErrorKind::TypeError, "json parse", e.to_string()))
        })?;

        pubsub.unsubscribe(&id)?;
        Ok(parsed)
    }
}
