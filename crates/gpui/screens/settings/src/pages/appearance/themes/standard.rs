use gpui::{AnyElement, IntoElement, ParentElement, SharedString, Styled, div};
use selixyyap_core::{
    i18n::tr,
    standard_theme::{self, STANDARD},
};
use selixyyap_gpui_kit::{color, metrics};
use selixyyap_layout::Themes;

use super::{
    choose::keep_client,
    tiles::{grid, sub_heading, theme_swatch},
};
use crate::common::{Ui, stack};

const LIGHT_FIRST: [usize; 4] = [3, 0, 1, 2];

pub(crate) fn default_themes(ui: Ui<'_>) -> AnyElement {
    let session = ui.handle.session();
    let app = session.read(ui.cx).app();
    let none = app.client_theme().is_none();
    let chosen = Themes::read(session.read(ui.cx).layout())
        .chosen_id()
        .to_owned();
    let tiles = LIGHT_FIRST
        .iter()
        .filter_map(|&index| STANDARD.get(index))
        .filter_map(|entry| {
            let standard = standard_theme::standard(entry.id)?;
            Some(theme_swatch(
                ui,
                SharedString::from(entry.id),
                div().bg(color(entry.theme.chat)),
                (none && chosen == entry.id, false),
                keep_client(session, standard, None),
            ))
        })
        .collect();
    stack()
        .gap(gpui::px(metrics::SPACE_SM))
        .child(sub_heading(ui, tr("settings.appearance.default_themes")))
        .child(grid(tiles))
        .into_any_element()
}
