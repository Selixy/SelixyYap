use gpui::EventEmitter;

use super::Conversation;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConversationEvent {
    Members(bool),
}

impl EventEmitter<ConversationEvent> for Conversation {}
