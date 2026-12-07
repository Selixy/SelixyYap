use std::sync::OnceLock;

use gpui::{SharedString, Window};

const CODE_FAMILIES: [&str; 8] = [
    "gg mono",
    "JetBrains Mono",
    "DejaVu Sans Mono",
    "Noto Sans Mono",
    "Liberation Mono",
    "Adwaita Mono",
    "Consolas",
    "Menlo",
];

pub fn code_family(window: &Window) -> Option<SharedString> {
    static FAMILY: OnceLock<Option<SharedString>> = OnceLock::new();
    FAMILY
        .get_or_init(|| {
            let installed = window.text_system().all_font_names();
            CODE_FAMILIES
                .into_iter()
                .find(|family| installed.iter().any(|name| name == family))
                .map(SharedString::from)
        })
        .clone()
}

pub(crate) fn is_code_family(family: &str) -> bool {
    CODE_FAMILIES.contains(&family)
}
