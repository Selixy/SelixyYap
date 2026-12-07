use serde_json::Value;

use super::{CONTRACT, Capability};

#[derive(Debug, PartialEq, Eq)]
pub enum ContractError {
    Unreadable,
    Refused(String),
    Version(Option<u64>),
    Capability(Capability),
}

pub fn reply(line: &str, id: u64) -> Option<Result<Value, ContractError>> {
    let Ok(answer) = serde_json::from_str::<Value>(line) else {
        return Some(Err(ContractError::Unreadable));
    };
    if answer.get("id").and_then(Value::as_u64) != Some(id) {
        return None;
    }
    if answer.get("ok") == Some(&Value::Bool(false)) {
        let why = answer.get("error").and_then(Value::as_str).unwrap_or("");
        return Some(Err(ContractError::Refused(why.to_owned())));
    }
    Some(Ok(answer))
}

pub fn welcome(answer: &Value, wanted: Capability) -> Result<(), ContractError> {
    let version = answer.get("protocol").and_then(Value::as_u64);
    if version != Some(CONTRACT) {
        return Err(ContractError::Version(version));
    }
    let lacking = answer
        .get("capabilities")
        .and_then(Value::as_array)
        .is_some_and(|declared| {
            !declared
                .iter()
                .any(|found| serde_json::to_value(wanted).is_ok_and(|name| *found == name))
        });
    if lacking {
        return Err(ContractError::Capability(wanted));
    }
    Ok(())
}
