use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_core::application::Action;
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};

use crate::composer::Composer;

pub(super) fn send(composer: &Composer, cx: &Context<'_, Composer>) -> impl IntoElement + use<> {
    let theme = theme(cx);
    let ready = !composer.input.read(cx).text().trim().is_empty();
    let group = SharedString::from("composer-send");
    let ink = if ready {
        color(theme.accent)
    } else {
        color(theme.muted)
    };
    let glyph = Glyph::new(Icon::SendHorizontal)
        .size(metrics::ICON)
        .color(ink);
    let glyph = if ready {
        glyph.group_hover(group.clone(), color(theme.accent_hover))
    } else {
        glyph
    };
    let click = cx.listener(move |composer, _, _, cx| {
        composer
            .session
            .update(cx, |session, cx| session.dispatch(Action::Send, cx));
    });
    div()
        .id("composer-send")
        .group(group)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(metrics::SEND_BUTTON))
        .when(ready, |button| button.cursor_pointer().on_click(click))
        .child(glyph)
}
