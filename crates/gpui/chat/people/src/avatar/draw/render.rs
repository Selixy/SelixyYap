use gpui::{
    App, Div, InteractiveElement, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px,
};
use selixyyap_gpui_kit::{color, theme};

use super::layers::{decoration, face};
use crate::{
    Avatar,
    avatar::mark::{logo_mark, status_mark},
    common::opens_person,
};

fn mark(avatar: &Avatar, cx: &mut App) -> Option<Div> {
    let colors = theme(cx);
    let ground = avatar.ground.unwrap_or_else(|| color(colors.chat));
    if let Some(network) = avatar.logo {
        return Some(logo_mark(network, avatar.size, ground, cx));
    }
    avatar
        .status
        .map(|status| status_mark(status, avatar.size, ground, colors))
}

impl RenderOnce for Avatar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let root = div()
            .id(self.id.clone())
            .relative()
            .flex_none()
            .size(px(self.size))
            .child(face(&self, theme(cx), cx))
            .children(decoration(&self))
            .children(mark(&self, cx));
        match self.user {
            Some(user) => opens_person(root, self.ctx, user),
            None => root,
        }
    }
}
