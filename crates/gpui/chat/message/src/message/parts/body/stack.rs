use gpui::{AnyElement, App, IntoElement};

use super::{
    content::{edited_alone, text},
    status::{delivery, ephemeral},
    upload::upload,
};
use crate::{
    accessories::accessories,
    message::{parts::forwarded, row::Message},
};

pub(crate) fn stack(view: &Message, cx: &App) -> Vec<AnyElement> {
    let message = &view.message;
    let mut stack = Vec::new();
    if message.forwarded {
        stack.push(forwarded(cx).into_any_element());
    }
    let edited = match &view.editor {
        Some(editor) => {
            stack.push(editor.clone().into_any_element());
            None
        }
        None => {
            stack.extend(text(view, cx));
            edited_alone(view, cx)
        }
    };
    stack.extend(accessories(message, &view.ctx, edited, cx));
    stack.extend(upload(message, &view.ctx, cx).map(IntoElement::into_any_element));
    stack.extend(delivery(message, cx).map(IntoElement::into_any_element));
    stack.extend(ephemeral(message, cx).map(IntoElement::into_any_element));
    stack
}
