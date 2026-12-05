use gpui::{
    App, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, prelude::FluentBuilder, px,
};

use crate::{color, metrics, theme};

const RING_WIDTH: f32 = 2.0;

#[derive(IntoElement)]
pub struct Badge {
    label: SharedString,
    ring: Option<Hsla>,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            ring: None,
        }
    }

    pub fn ring(mut self, ring: Hsla) -> Self {
        self.ring = Some(ring);
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.label.is_empty() {
            return div();
        }
        let theme = theme(cx);
        let border = if self.ring.is_some() { RING_WIDTH } else { 0.0 };
        let side = metrics::BADGE + 2.0 * border;
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .h(px(side))
            .min_w(px(side))
            .px(px(metrics::SPACE_XXS))
            .rounded_full()
            .bg(color(theme.danger))
            .text_color(color(theme.on_danger))
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .line_height(px(metrics::BADGE))
            .font_weight(FontWeight::BOLD)
            .when_some(self.ring, |badge, ring| badge.border_2().border_color(ring))
            .child(self.label)
    }
}
