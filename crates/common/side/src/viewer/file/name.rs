use std::path::Path;

use selixyyap_core::links;

const UNNAMED: &str = "attachment";

pub fn suggested_name(name: &str) -> String {
    let name = Path::new(name)
        .file_name()
        .map(|name| {
            name.to_string_lossy()
                .chars()
                .filter(|&c| !c.is_control() && !links::hidden(c))
                .collect::<String>()
                .trim_start_matches(['.', ' '])
                .to_owned()
        })
        .unwrap_or_default();
    if name.is_empty() {
        UNNAMED.into()
    } else {
        name
    }
}
