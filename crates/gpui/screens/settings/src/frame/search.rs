use gpui::{
    AppContext, Context, Entity, IntoElement, ParentElement, Styled, Subscription, div, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Glyph, Icon, TextInput, TextInputEvent, color, metrics, plain_theme};

use crate::{
    common::{SEARCH_HEIGHT, SEARCH_TEXT_INSET},
    root::Settings,
};

pub(crate) fn make_search(cx: &mut Context<'_, Settings>) -> (Entity<TextInput>, Subscription) {
    let input = cx.new(|cx| {
        TextInput::new(cx)
            .placeholder(tr("settings.search_settings"))
            .bare()
    });
    let watch = cx.subscribe(&input, |screen, _, event, cx| match event {
        TextInputEvent::Cancelled => screen.escape(cx),
        _ => cx.notify(),
    });
    (input, watch)
}

pub(crate) fn search_field(input: &Entity<TextInput>, cx: &gpui::App) -> impl IntoElement {
    let colors = plain_theme(cx);
    div()
        .flex()
        .items_center()
        .w_full()
        .h(px(SEARCH_HEIGHT))
        .pl(px(metrics::SPACE_XXS))
        .rounded(px(metrics::RADIUS_SM))
        .border(px(metrics::BORDER))
        .border_color(color(colors.outline_field))
        .bg(color(colors.field))
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(metrics::SEARCH_ICON_BOX))
                .flex_none()
                .child(
                    Glyph::new(Icon::Search)
                        .size(metrics::ICON_SMALL)
                        .color(color(colors.muted)),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .pl(px(SEARCH_TEXT_INSET))
                .child(input.clone()),
        )
}
