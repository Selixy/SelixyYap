use std::sync::Arc;

use gpui::IntoElement;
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

    pub fn flash(mut self, flash: Option<u64>) -> Self {
        self.flash = flash;
        self
    }
}
