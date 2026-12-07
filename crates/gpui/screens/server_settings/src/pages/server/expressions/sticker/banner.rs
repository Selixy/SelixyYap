use gpui::{
    AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, linear_color_stop,
    linear_gradient, px,
};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{
    BOOST_BANNER_INKS, BOOST_INK, Button, ButtonKind, ButtonSize, metrics, rgb_color,
};

use crate::common::{Ui, note, stack};

const BANNER_PADDING: f32 = 40.0;
const BANNER_TITLE: f32 = 24.0;
const BANNER_TITLE_LINE: f32 = 32.0;
const BANNER_ANGLE: f32 = 90.0;

fn action(id: &'static str, label: &'static str) -> Button {
    Button::new(id, tr(label))
        .kind(ButtonKind::Overlay)
        .size(ButtonSize::Md)
}

pub(super) fn banner(ui: Ui<'_>) -> AnyElement {
    let checkout = ui.handle.act(|screen, _, cx| {
        screen.local.checkout = Some(0);
        screen.dispatch(Action::ReadBoostOffer, cx);
    });
    let learn = ui.handle.act(|screen, _, cx| {
        screen.local.learn = true;
        screen.local.learn_scroll = Default::default();
        screen.local.learn_question = None;
        cx.notify();
    });
    stack()
        .items_center()
        .text_center()
        .gap(px(metrics::SPACE_XXS))
        .py(px(BANNER_PADDING))
        .px(px(metrics::SPACE_LG))
        .rounded(px(metrics::RADIUS_SM))
        .bg(linear_gradient(
            BANNER_ANGLE,
            linear_color_stop(rgb_color(BOOST_BANNER_INKS[0]), 0.0),
            linear_color_stop(rgb_color(BOOST_BANNER_INKS[1]), 1.0),
        ))
        .child(
            div()
                .text_size(px(BANNER_TITLE))
                .line_height(px(BANNER_TITLE_LINE))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb_color(BOOST_INK))
                .child(tr("server_settings.boost.take_a_boost")),
        )
        .child(
            div()
                .text_size(px(metrics::TEXT_SIZE))
                .line_height(px(metrics::NAV_LINE_HEIGHT))
                .max_w(px(metrics::STICKER_BANNER_TEXT_WIDTH))
                .text_color(rgb_color(BOOST_INK))
                .child(tr("server_settings.boost.unlock_more_stickers")),
        )
        .child(
            div()
                .flex()
                .pt(px(metrics::SPACE_LG - metrics::SPACE_XXS))
                .gap(px(metrics::SPACE_XS))
                .child(
                    action("stickers-boost", "server_settings.boost.boost_server")
                        .on_click(checkout),
                )
                .child(action("stickers-learn", "common.learn_more").on_click(learn)),
        )
        .into_any_element()
}

pub(super) fn no_boost(ui: Ui<'_>) -> AnyElement {
    stack()
        .w(px(metrics::STICKER_CARD_WIDTH))
        .child(
            div()
                .text_size(px(metrics::TEXT_SIZE))
                .line_height(px(metrics::NAV_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(ui.ink(|theme| theme.text))
                .child(tr("server_settings.boost.no_boost_yet")),
        )
        .gap(px(metrics::SPACE_XXS))
        .child(
            note(ui, tr("server_settings.boost.no_boost_yet_text"))
                .text_color(ui.ink(|theme| theme.text)),
        )
        .into_any_element()
}
