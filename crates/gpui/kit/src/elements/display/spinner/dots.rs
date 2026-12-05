use gpui::{App, ElementId, Hsla, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px};

use super::pulse::Pulse;
use crate::{color, metrics, theme};

const DOTS: usize = 3;
const DIM_OPACITY: f32 = 0.3;

#[derive(IntoElement)]
pub struct Spinner {
    id: ElementId,
    color: Option<Hsla>,
    size: f32,
    gap: Option<f32>,
}

impl Spinner {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            color: None,
            size: metrics::SPINNER_DOT,
            gap: None,
        }
    }

    pub fn typing(id: impl Into<ElementId>) -> Self {
        Self::new(id)
            .size(metrics::TYPING_DOT)
            .gap(metrics::TYPING_DOT_GAP)
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    pub fn size(mut self, dot: f32) -> Self {
        self.size = dot;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let pulse = window.use_keyed_state(self.id, cx, |window, cx| Pulse::new(DOTS, window, cx));
        let step = pulse.read(cx).step;
        let ink = self.color.unwrap_or_else(|| color(theme(cx).muted));
        let size = self.size;
        let gap = self.gap.unwrap_or(size / 2.0);
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(gap))
            .children((0..DOTS).map(move |dot| {
                div()
                    .size(px(size))
                    .rounded_full()
                    .bg(ink)
                    .opacity(if dot == step { 1.0 } else { DIM_OPACITY })
            }))
    }
}
