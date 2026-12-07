pub(in crate::discord_text) fn kept_source(content: &str, body: &str) -> Option<Box<str>> {
    (!content.is_empty() && content != body).then(|| content.into())
}
