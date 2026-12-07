use gpui::{App, ElementId, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::{chat::ChatMessage, discord::sender_user};
use selixyyap_gpui_kit::metrics;

use crate::{Badge, BadgeKind, Name};

#[derive(IntoElement)]
pub struct Author {
    name: Name,
    badges: Vec<BadgeKind>,
    ctx: ChatContext,
}

impl Author {
    pub fn new(name: Name, ctx: ChatContext) -> Self {
        Self {
            name,
            badges: Vec::new(),
            ctx,
        }
    }

    pub fn message(id: impl Into<ElementId>, message: &ChatMessage, ctx: ChatContext) -> Self {
        let sender = message.sender.as_str();
        let mut name = Name::new(id, message.author.clone(), ctx.clone())
            .color(message.color)
            .style(message.style.as_deref().copied());
        if !sender.is_empty() {
            name = name.user(sender_user(sender).unwrap_or(sender));
        }
        let badges = [
            message.tag.clone().map(BadgeKind::Tag),
            message.new_member.then_some(BadgeKind::NewMember),
            message.bot.then(|| BadgeKind::app(message.verified_app)),
        ];
        Self {
            name,
            badges: badges.into_iter().flatten().collect(),
            ctx,
        }
    }

    pub fn badge(mut self, badge: BadgeKind) -> Self {
        self.badges.push(badge);
        self
    }
}

impl RenderOnce for Author {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let ctx = self.ctx;
        div()
            .flex()
            .min_w_0()
            .items_center()
            .gap(px(metrics::SPACE_XXS))
            .child(self.name)
            .children(
                self.badges
                    .into_iter()
                    .map(|badge| Badge::new(badge, ctx.clone())),
            )
    }
}
