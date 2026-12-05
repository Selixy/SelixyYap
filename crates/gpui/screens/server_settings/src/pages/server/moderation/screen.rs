use gpui::AnyElement;
use selixyyap_core::application::{ServerSettings, SettingsPage};

use super::bans::ban_dialog;
use crate::common::Ui;

pub(crate) fn moderation_dialogs(ui: Ui<'_>, core: &ServerSettings) -> Option<AnyElement> {
    match core.page.as_ref()? {
        SettingsPage::Bans(page) => ban_dialog(ui, core, page),
        _ => None,
    }
}
