use gpui::AnyElement;
use selixyyap_core::application::{ServerSettings, SettingsPage};

use super::{
    emoji::{emoji_dialog, emoji_fields},
    sticker::{sticker_dialog, sticker_fields},
};
use crate::common::{Ui, Want};

pub(crate) fn expression_dialog(ui: Ui<'_>, core: &ServerSettings) -> Option<AnyElement> {
    match core.page.as_ref()? {
        SettingsPage::Emoji(page) if !page.skips_editor() => emoji_dialog(ui, page),
        SettingsPage::Stickers(page) => sticker_dialog(ui, core, page),
        _ => None,
    }
}

pub(crate) fn expression_fields(page: &SettingsPage) -> Vec<Want> {
    match page {
        SettingsPage::Emoji(page) => emoji_fields(page),
        SettingsPage::Stickers(page) => sticker_fields(page),
        _ => Vec::new(),
    }
}
