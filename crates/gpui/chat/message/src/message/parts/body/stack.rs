use gpui::{AnyElement, App, IntoElement};

use super::{
    content::text,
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
    stack.extend(text(view, cx));
    stack.extend(accessories(message, &view.ctx, cx));
    stack.extend(upload(message, &view.ctx, cx).map(IntoElement::into_any_element));
    stack.extend(delivery(message, cx).map(IntoElement::into_any_element));
    stack.extend(ephemeral(message, cx).map(IntoElement::into_any_element));
    stack
}
