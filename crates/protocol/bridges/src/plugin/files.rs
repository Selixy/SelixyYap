use std::path::Path;

use selixyyap_model::private;

pub fn write_json(path: &Path, value: &impl serde::Serialize, warning: &str) {
    let result = path
        .parent()
        .map_or(Ok(()), private::folder)
        .and_then(|()| private::write(path, serde_json::json!(value).to_string().as_bytes()));
    if let Err(error) = result {
        tracing::warn!(%error, "{}", warning);
    }
}
