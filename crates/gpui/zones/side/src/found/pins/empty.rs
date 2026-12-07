use gpui::{
    App, Div, FontWeight, ImageSource, ParentElement, Styled, div, img, prelude::FluentBuilder,
    px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{color, metrics, theme};

use super::picture::no_pins;
use crate::found::common::tip;

pub(super) fn empty(direct: bool, cx: &App) -> Div {
    let words = match direct {
        true => tr("header_popovers.this_conversation_doesn_t_have_any_pinne"),
        false => tr("header_popovers.this_channel_doesn_t_have_any_pinned_mes"),
    };
    let picture = div()
        .flex()
        .justify_center()
        .size(px(metrics::NO_PINS_PICTURE))
        .children(no_pins().map(|picture| {
            img(ImageSource::Render(picture))
                .w(px(metrics::NO_PINS_PICTURE_WIDTH))
                .h(px(metrics::NO_PINS_PICTURE))
        }));
    let text = div()
        .mt(px(metrics::NO_PINS_TEXT_GAP))
        .text_center()
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::NAV_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color(theme(cx).text))
        .child(words);
    let placeholder = div()
        .flex()
        .flex_col()
        .items_center()
        .pt(px(metrics::SPACE_MD))
        .pb(px(metrics::NO_PINS_BOTTOM))
        .child(picture)
        .child(text);
    div()
        .flex()
        .flex_col()
        .w_full()
        .child(placeholder)
        .when(!direct, |empty| {
            let hint = tr("header_popovers.users_with_pin_messages_can_pin_from_menu");
            empty.child(tip(hint, cx))
        })
}
