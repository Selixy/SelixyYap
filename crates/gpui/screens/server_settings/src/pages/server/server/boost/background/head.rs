use gpui::{AnyElement, Div, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    chat::ServerPicture,
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::{Glyph, Icon, metrics, wash_color};

use crate::common::{Ui, heading, web_linked_note};

fn badge(ui: Ui<'_>, level: u8) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .px(px(metrics::SPACE_XXS))
        .rounded_full()
        .bg(wash_color(metrics::BOOST_BADGE_WASH))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .text_color(ui.ink(|theme| theme.text))
        .child(
            Glyph::new(Icon::Boost)
                .size(metrics::ICON_SMALL)
                .color(ui.ink(|theme| theme.text)),
        )
        .child(fill(tr("server_settings.boost.level_badge"), &[&level]))
        .into_any_element()
}

pub(super) fn head(ui: Ui<'_>, title: &'static str, level: u8) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .child(heading(ui, title))
        .child(badge(ui, level))
}

pub(super) fn recommended(ui: Ui<'_>, words: &str, (id, url): (&'static str, &'static str)) -> Div {
    let learn = tr("common.learn_more");
    let words = format!("{words} {learn}.");
    web_linked_note(ui, id, (words.into(), learn), url)
}

pub(super) fn note_end(kind: ServerPicture) -> f32 {
    match kind {
        ServerPicture::Banner => metrics::SPACE_XS,
        _ => 0.0,
    }
}
