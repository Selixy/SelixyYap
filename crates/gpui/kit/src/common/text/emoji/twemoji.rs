use gpui::{
    App, Div, IntoElement, ObjectFit, ParentElement, RenderOnce, SharedString, Styled, StyledImage,
    Window, div, img, px,
};

use selixyyap_gpui_constants::image;

use crate::metrics;

#[derive(IntoElement)]
pub struct Twemoji {
    emoji: SharedString,
    side: f32,
}

impl Twemoji {
    pub fn new(emoji: impl Into<SharedString>, side: f32) -> Self {
        Self {
            emoji: emoji.into(),
            side,
        }
    }
}

impl RenderOnce for Twemoji {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let room = div().flex_none().size(px(self.side));
        match image(&self.emoji, self.side, window.scale_factor()) {
            Some(picture) => room.child(img(picture).size_full().object_fit(ObjectFit::Contain)),
            None => room
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(self.side * 0.85))
                .child(self.emoji),
        }
    }
}

pub fn lone_emoji(emoji: impl Into<SharedString>, side: f32) -> Div {
    div()
        .flex_none()
        .text_size(px(side / metrics::INLINE_EMOJI_SCALE))
        .line_height(px(side))
        .child(emoji.into())
}
