use gpui::{IntoElement, SharedString};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::chat::ServerTag;

#[derive(Clone)]
pub enum BadgeKind {
    Bot,
    Tag(ServerTag),
    NewMember,
    OriginalPoster,
    Official,
    RoleIcon(SharedString),
    Owner,
    Boosting(SharedString),
    TimedOut,
}

#[derive(IntoElement)]
pub struct Badge {
    pub(crate) kind: BadgeKind,
    pub(crate) ctx: ChatContext,
}

impl Badge {
    pub fn new(kind: BadgeKind, ctx: ChatContext) -> Self {
        Self { kind, ctx }
    }
}
