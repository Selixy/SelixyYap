use std::collections::HashMap;

use anyhow::{Result, anyhow};
use futures_util::StreamExt;
use zbus::{
    MessageStream,
    zvariant::{OwnedValue, Value},
};

pub(super) async fn response(
    signals: &mut MessageStream,
    request: &str,
) -> Result<HashMap<String, OwnedValue>> {
    while let Some(message) = signals.next().await {
        let message = message?;
        let header = message.header();
        if header
            .member()
            .is_none_or(|member| member.as_str() != "Response")
            || header.path().is_none_or(|path| path.as_str() != request)
        {
            continue;
        }
        let (code, results) = message
            .body()
            .deserialize::<(u32, HashMap<String, OwnedValue>)>()?;
        return match code {
            0 => Ok(results),
            1 => Err(anyhow!("the shortcuts were declined")),
            _ => Err(anyhow!("the portal failed ({code})")),
        };
    }
    Err(anyhow!("the session bus closed"))
}

pub(super) fn described(results: &HashMap<String, OwnedValue>) -> HashMap<String, String> {
    results
        .get("shortcuts")
        .and_then(|value| {
            Vec::<(String, HashMap<String, OwnedValue>)>::try_from(value.try_clone().ok()?).ok()
        })
        .map(|shortcuts| given(&shortcuts))
        .unwrap_or_default()
}

pub(super) fn given(
    shortcuts: &[(String, HashMap<String, OwnedValue>)],
) -> HashMap<String, String> {
    shortcuts
        .iter()
        .map(|(id, details)| {
            let text = match details.get("trigger_description").map(|value| &**value) {
                Some(Value::Str(text)) => text.to_string(),
                _ => String::new(),
            };
            (id.clone(), text)
        })
        .collect()
}
