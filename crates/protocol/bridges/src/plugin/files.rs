use std::path::Path;

pub fn write_json(path: &Path, value: &impl serde::Serialize, warning: &str) {
    let result = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(path, serde_json::json!(value).to_string()));
    if let Err(error) = result {
        tracing::warn!(%error, "{}", warning);
    }
}
