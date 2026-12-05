use gpui::{
    App, Div, ElementId, InteractiveElement, Pixels, Point, Stateful, StatefulInteractiveElement,
    Styled, Window, div,
};
use selixyyap_chat_core::{ChatContext, ChatEvent, Surface};
use selixyyap_core::chat::ChatMessage;

use crate::common::FILE_REVEAL;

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
