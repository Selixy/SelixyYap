use gpui::AnyElement;
use selixyyap_core::i18n::tr;

use super::{
    messages::{chat_box_toggles, message_toggles},
    themes::{color_themes, default_themes, nitro_card, preview_button},
};
use crate::common::{Ui, page_section_with};

fn theme_rows(ui: Ui<'_>) -> Vec<AnyElement> {
    let mut rows = vec![default_themes(ui)];
    rows.extend(nitro_card(ui));
    rows.push(color_themes(ui));
    rows
}

pub(crate) fn appearance_sections(ui: Ui<'_>) -> Vec<AnyElement> {
    vec![
        page_section_with(
            ui,
            tr("settings.appearance.theme"),
            Some(preview_button(ui)),
            theme_rows(ui),
        ),
        page_section_with(ui, tr("common.messages"), None, message_toggles(ui)),
        page_section_with(
            ui,
            tr("settings.appearance.chat_box"),
            None,
            chat_box_toggles(ui),
        ),
    ]
}
