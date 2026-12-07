use std::sync::Arc;

use gpui::{
    App, ElementId, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
};
use selixyyap_chat_core::{ChatContext, Slot};
use selixyyap_markdown::{Body, ends_in_text};

use crate::flow::Bind;

use super::{
    Look,
    blocks::{Page, block, lone_tail},
};

#[derive(IntoElement)]
pub struct RichText {
    id: ElementId,
    body: Arc<Body>,
    ctx: ChatContext,
    look: Look,
    slot: Option<Slot>,
    tail: Option<(SharedString, Hsla)>,
}

impl RichText {
    pub fn new(id: impl Into<ElementId>, body: Arc<Body>, ctx: ChatContext, look: Look) -> Self {
        Self {
            id: id.into(),
            body,
            slot: ctx.slot(),
            ctx,
            look,
            tail: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn tail(mut self, text: impl Into<SharedString>, ink: Hsla) -> Self {
        self.tail = Some((text.into(), ink));
        self
    }
}

impl RenderOnce for RichText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let last = self.body.parts.len().checked_sub(1);
        let inline = last.filter(|&index| ends_in_text(&self.body, index));
        let page = Page::new(&self.ctx, self.look, self.body.jumbo, window, cx);
        let mut column = div().flex().flex_col().w_full().min_w_0();
        for (index, part) in self.body.parts.iter().enumerate() {
            let tail = self.tail.as_ref().filter(|_| inline == Some(index));
            let id = ElementId::NamedChild(Box::new(self.id.clone()), index.to_string().into());
            let bind = self.slot.as_ref().map(|slot| Bind {
                select: slot.select.clone(),
                key: slot.key(index),
            });
            column = column.child(block(&page, id, part, (tail, bind), window));
        }
        match self.tail.filter(|_| inline.is_none()) {
            Some((text, ink)) => column.child(lone_tail(text, ink)),
            None => column,
        }
    }
}
