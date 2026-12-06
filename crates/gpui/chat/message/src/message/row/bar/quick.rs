use gpui::{
    AnyElement, App, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_chat_core::ChatEvent;
use selixyyap_gpui_kit::{Twemoji, color, metrics, theme};

use crate::message::row::message::Message;

const SHOWN: usize = 3;
const EMOJI_SIZE: f32 = 20.0;
const SEPARATOR_MARGIN: f32 = 4.0;

fn reaction(key: &str, view: &Message, hover: gpui::Hsla) -> AnyElement {
    let (ctx, item) = (view.ctx.clone(), view.message.item.clone());
    let key = key.to_owned();
    div()
        .id(SharedString::from(key.clone()))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(metrics::ACTION_BAR_BUTTON))
        .rounded(px(metrics::ACTION_BAR_RADIUS))
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .child(Twemoji::new(key.clone(), EMOJI_SIZE))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            let event = ChatEvent::React {
                item: item.clone(),
                key: key.clone(),
            };
            ctx.emit(&event, window, cx);
        })
        .into_any_element()
}

fn separator(cx: &App) -> AnyElement {
    div()
        .flex_none()
        .my_auto()
        .mx(px(SEPARATOR_MARGIN))
        .w(px(metrics::BORDER))
        .h(px(metrics::HEADER_DIVIDER_HEIGHT))
        .bg(color(theme(cx).edge))
        .into_any_element()
}

pub(super) fn quick(view: &Message, cx: &App) -> Vec<AnyElement> {
    let hover = color(theme(cx).hover);
    let mut shown: Vec<AnyElement> = view
        .ctx
        .quick
        .iter()
        .take(SHOWN)
        .map(|key| reaction(key, view, hover))
        .collect();
    shown.push(separator(cx));
    shown
}
