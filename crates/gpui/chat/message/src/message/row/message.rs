use std::sync::Arc;

use gpui::{AnyView, IntoElement};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::chat::ChatMessage;

#[derive(IntoElement)]
pub struct Message {
    pub(crate) message: Arc<ChatMessage>,
    pub(crate) ctx: ChatContext,
    pub(crate) grouped: bool,
    pub(crate) fresh: bool,
    pub(crate) replying: bool,
    pub(crate) flash: Option<u64>,
    pub(crate) editor: Option<AnyView>,
}

impl Message {
    pub fn new(message: Arc<ChatMessage>, ctx: ChatContext) -> Self {
        Self {
            message,
            ctx,
            grouped: false,
            fresh: false,
            replying: false,
            flash: None,
            editor: None,
        }
    }

    pub fn grouped(mut self, grouped: bool) -> Self {
        self.grouped = grouped;
        self
    }

    pub fn fresh(mut self, fresh: bool) -> Self {
        self.fresh = fresh;
        self
    }

    pub fn replying(mut self, replying: bool) -> Self {
        self.replying = replying;
        self
    }

    pub fn editor(mut self, editor: Option<AnyView>) -> Self {
        self.editor = editor;
        self
    }
}
