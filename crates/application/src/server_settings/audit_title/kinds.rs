use selixyyap_i18n::i18n::later;
use selixyyap_model::chat::AuditChange;

fn new_value<'a>(changes: &'a [AuditChange], key: &str) -> Option<&'a serde_json::Value> {
    changes
        .iter()
        .find(|change| change.key == key)
        .map(|change| &change.new)
}

pub(super) fn channel_kind(changes: &[AuditChange]) -> &'static str {
    match new_value(changes, "type").and_then(serde_json::Value::as_u64) {
        Some(13) => later("server_settings.audit_log.created_stage_channel"),
        Some(2) => later("server_settings.audit_log.created_voice_channel"),
        Some(4) => later("server_settings.audit_log.created_category"),
        Some(15) => later("server_settings.audit_log.created_forum_channel"),
        Some(16) => later("server_settings.audit_log.created_media_channel"),
        Some(5) => later("server_settings.audit_log.created_announcement_channel"),
        _ => later("server_settings.audit_log.created_text_channel"),
    }
}

pub(super) fn thread_kind(changes: &[AuditChange]) -> &'static str {
    match new_value(changes, "type").and_then(serde_json::Value::as_u64) {
        Some(12) => later("server_settings.audit_log.created_private_thread"),
        Some(10) => later("server_settings.audit_log.created_announcement_thread"),
        _ => later("server_settings.audit_log.created_thread"),
    }
}

pub(super) fn featured_kind(changes: &[AuditChange]) -> &'static str {
    match new_value(changes, "entity_type").and_then(serde_json::Value::as_str) {
        Some("message") => later("server_settings.audit_log.featured_message"),
        Some("forum_post") => later("server_settings.audit_log.featured_forum_post"),
        _ => later("server_settings.audit_log.featured_something"),
    }
}
