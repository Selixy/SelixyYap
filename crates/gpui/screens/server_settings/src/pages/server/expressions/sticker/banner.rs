use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px, white};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, metrics};

use crate::common::{Ui, note, stack};

const BANNER_PADDING: f32 = 40.0;
const BANNER_TITLE: f32 = 24.0;
const BANNER_TITLE_LINE: f32 = 32.0;

fn action(id: &'static str, label: &'static str, kind: ButtonKind) -> Button {
    Button::new(id, tr(label)).kind(kind).size(ButtonSize::Md)
}

pub(super) fn banner(ui: Ui<'_>) -> AnyElement {
    stack()
        .items_center()
        .text_center()
        .gap(px(metrics::SPACE_MD))
        .py(px(BANNER_PADDING))
        .px(px(metrics::SPACE_LG))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ui.ink(|theme| theme.accent))
        .child(
            div()
                .text_size(px(BANNER_TITLE))
                .line_height(px(BANNER_TITLE_LINE))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(white())
                .child(tr("server_settings.boost.take_a_boost")),
        )
        .child(
            div()
                .text_size(px(metrics::TEXT_SIZE))
                .line_height(px(metrics::LINE_HEIGHT))
                .text_color(white())
                .child(tr("server_settings.boost.unlock_more_stickers")),
        )
        .child(
            div()
                .flex()
                .gap(px(metrics::SPACE_XS))
                .child(action("stickers-boost", "server_settings.boost.boost_server", ButtonKind::Secondary))
                .child(action("stickers-learn", "common.learn_more", ButtonKind::Secondary)),
        )
        .into_any_element()
}

pub(super) fn no_boost(ui: Ui<'_>) -> AnyElement {
    stack()
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_color(ui.ink(|theme| theme.text))
                .child(tr("server_settings.boost.no_boost_yet")),
        )
        .child(note(ui, tr("server_settings.boost.no_boost_yet_text")))
        .into_any_element()
}
