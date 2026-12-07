use anyhow::{Context, Result};
use serde_json::Value;

pub(crate) fn count(body: &Value) -> Result<usize> {
    body.get("user_sessions")
        .and_then(Value::as_array)
        .map(Vec::len)
        .context("no list of sessions in Discord's answer")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::count;

    #[test]
    fn counts_the_sessions_discord_lists() {
        let body = json!({"user_sessions": [{"id_hash": "a"}, {"id_hash": "b"}]});
        assert_eq!(count(&body).ok(), Some(2));
        assert!(count(&json!({"message": "no"})).is_err());
    }
}
