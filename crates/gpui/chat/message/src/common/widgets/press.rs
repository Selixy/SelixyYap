use gpui::{
    App, Corner, Div, ElementId, Hsla, InteractiveElement, ParentElement, Pixels, Point,
    SharedString, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_chat_core::{ChatContext, ChatEvent, Surface};
use selixyyap_core::chat::ChatMessage;
use selixyyap_gpui_kit::metrics;

use crate::common::FILE_REVEAL;

const UNDERLINED: &str = "underlined-on-hover";

pub(crate) fn pressable(
    id: impl Into<ElementId>,
    ctx: &ChatContext,
    event: ChatEvent,
) -> Stateful<Div> {
    let element = div().id(id);
    if ctx.surface == Surface::Preview {
        return element;
    }
    let ctx = ctx.clone();
    element.cursor_pointer().on_click(move |_, window, cx| {
        cx.stop_propagation();
        ctx.emit(&event, window, cx);
    })
}

pub(crate) fn underlined_on_hover(
    button: Stateful<Div>,
    words: impl Into<SharedString>,
    ink: Hsla,
) -> Stateful<Div> {
    let rule = div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(px(metrics::BORDER))
        .bg(ink)
        .invisible()
        .group_hover(UNDERLINED, |style| style.visible());
    button
        .relative()
        .group(UNDERLINED)
        .child(words.into())
        .child(rule)
}

pub(crate) fn open_menu(
    ctx: &ChatContext,
    item: &str,
    position: Point<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    cx.stop_propagation();
    let event = ChatEvent::Menu {
        item: item.to_owned(),
        position,
        anchor: Corner::TopLeft,
    };
    ctx.emit(&event, window, cx);
}

pub(crate) fn covered(message: &ChatMessage, ctx: &ChatContext, index: usize) -> bool {
    message.attachments[index].spoiler && !ctx.is_revealed(&message.item, FILE_REVEAL + index)
}

pub(crate) fn attachment_event(
    message: &ChatMessage,
    ctx: &ChatContext,
    index: usize,
) -> ChatEvent {
    let item = message.item.clone();
    if covered(message, ctx, index) {
        ChatEvent::Reveal {
            item,
            index: FILE_REVEAL + index,
        }
    } else {
        ChatEvent::Attachment { item, index }
    }
}
