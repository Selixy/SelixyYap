use std::{borrow::Cow, fs, path::Path};

use gpui::{App, Global, SharedString};

pub const INTERFACE_FONT: &str = "gg sans";
pub const DISPLAY_FONT: &str = "ABC Ginto Discord Nord";

struct Installed;

impl Global for Installed {}

pub fn install_fonts(cx: &mut App, folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let faces: Vec<Cow<'static, [u8]>> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "ttf" || extension == "otf")
        })
        .filter_map(|path| fs::read(path).ok())
        .map(Cow::Owned)
        .collect();
    if faces.is_empty() {
        return;
    }
    if let Err(error) = cx.text_system().add_fonts(faces) {
        tracing::warn!("the interface font did not load: {error}");
        return;
    }
    let names = cx.text_system().all_font_names();
    if names.iter().any(|name| name == INTERFACE_FONT) {
        cx.set_global(Installed);
    }
}

pub fn interface_font(cx: &App) -> SharedString {
    if cx.has_global::<Installed>() {
        INTERFACE_FONT.into()
    } else {
        ".SystemUIFont".into()
    }
}
