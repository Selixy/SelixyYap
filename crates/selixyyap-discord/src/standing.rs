use anyhow::{Context, Result};
use serde_json::Value;

pub(crate) fn state(body: &Value) -> Result<u32> {
    body.pointer("/account_standing/state")
        .and_then(Value::as_u64)
        .and_then(|state| u32::try_from(state).ok())
        .context("no account standing in Discord's answer")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::state;

    #[test]
    fn reads_the_standing_discord_gives() {
        let body = json!({"account_standing": {"state": 100}});
        assert_eq!(state(&body).ok(), Some(100));
        assert!(state(&json!({"message": "no"})).is_err());
    }
}
