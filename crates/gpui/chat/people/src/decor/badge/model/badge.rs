use gpui::{IntoElement, SharedString};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::chat::ServerTag;

#[derive(Clone)]
pub enum BadgeKind {
    Bot,
    VerifiedApp,
    Tag(ServerTag),
    NewMember,
    OriginalPoster,
    Official,
    RoleIcon(SharedString),
    Owner,
    Boosting(SharedString),
    TimedOut,
}

impl BadgeKind {
    pub fn app(verified: bool) -> Self {
        match verified {
            true => Self::VerifiedApp,
            false => Self::Bot,
        }
    }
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
