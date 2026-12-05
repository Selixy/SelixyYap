use gpui::{
    AnyElement, App, BoxShadow, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    Refineable, StyleRefinement, Styled, Window, black, div, point, prelude::FluentBuilder, px,
};

use super::{Card, colors::CardColors};
use crate::{color, metrics};

const SHADOW_OPACITY: f32 = 0.14;
const SHADOW_DROP: f32 = 1.0;
const SHADOW_BLUR: f32 = 4.0;

impl Styled for Card {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Card {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = CardColors::of(cx);
        let line = color(colors.line);
        let last = self.sections.len().saturating_sub(1);
        let sections: Vec<AnyElement> = self
            .sections
            .into_iter()
            .enumerate()
            .map(|(index, section)| {
                div()
                    .p(px(metrics::SPACE_MD))
                    .border_color(line)
                    .when(index < last, Styled::border_b_1)
                    .child(section)
                    .into_any_element()
            })
            .collect();
        let mut card = div()
            .id(self.id)
            .flex()
            .flex_col()
            .rounded(px(metrics::RADIUS_LG))
            .border_1()
            .border_color(line)
            .bg(color(colors.rest))
            .hover(|style| style.bg(color(colors.hover)))
            .shadow(vec![BoxShadow {
                color: black().opacity(SHADOW_OPACITY),
                offset: point(px(0.), px(SHADOW_DROP)),
                blur_radius: px(SHADOW_BLUR),
                spread_radius: px(0.),
            }])
            .overflow_hidden()
            .children(self.head.map(|head| {
                div()
                    .p(px(metrics::SPACE_MD))
                    .bg(color(colors.head))
                    .child(head)
            }))
            .children(sections);
        card.style().refine(&self.style);
        card
    }
}
