use selixyyap_model::template::ServerTemplate;
use serde_json::Value;

fn seconds(stamp: &Value) -> u64 {
    stamp
        .as_str()
        .and_then(|stamp| chrono::DateTime::parse_from_rfc3339(stamp).ok())
        .and_then(|stamp| u64::try_from(stamp.timestamp()).ok())
        .unwrap_or_default()
}

pub(super) fn template(value: &Value) -> Option<ServerTemplate> {
    Some(ServerTemplate {
        code: value["code"].as_str()?.to_owned(),
        name: value["name"].as_str().unwrap_or_default().to_owned(),
        description: value["description"].as_str().unwrap_or_default().to_owned(),
        dirty: value["is_dirty"] == true,
        updated: seconds(&value["updated_at"]),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::template;

    #[test]
    fn a_template_keeps_its_code_and_unsynced_mark() {
        let value = json!({
            "code": "abc",
            "name": "Club",
            "description": null,
            "is_dirty": true,
            "updated_at": "1970-01-01T00:01:00+00:00"
        });
        let found = template(&value).expect("a template");
        assert_eq!((found.code.as_str(), found.dirty), ("abc", true));
        assert_eq!((found.description.as_str(), found.updated), ("", 60));
    }
}
