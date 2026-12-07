use serde_json::{Map, Value, json};

use super::CONTRACT;

pub fn request(id: u64, op: &str, mut fields: Map<String, Value>) -> String {
    fields.insert("id".to_owned(), json!(id));
    fields.insert("op".to_owned(), json!(op));
    Value::Object(fields).to_string()
}

pub fn hello(id: u64) -> String {
    let fields = Map::from_iter([("contract".to_owned(), json!(CONTRACT))]);
    request(id, "hello", fields)
}

pub fn cancel(id: u64, cancelled: u64) -> String {
    let fields = Map::from_iter([("request".to_owned(), json!(cancelled))]);
    request(id, "cancel", fields)
}
