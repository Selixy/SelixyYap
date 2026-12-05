use gpui::{
    AbsoluteLength, AnyElement, App, Corners, IntoElement, ParentElement, Refineable, RenderOnce,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder, px,
};

use super::{Panel, PanelEdge};
use crate::{color, rounded_ground, theme};

impl ParentElement for Panel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl Styled for Panel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Panel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let content = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .children(self.content);
        let ground = match self.surface {
            Some(surface) => div().bg(surface),
            None => {
                let radius = |length: Option<AbsoluteLength>| {
                    length.map_or(px(0.0), |length| length.to_pixels(window.rem_size()))
                };
                let radii = &self.style.corner_radii;
                let corners = Corners {
                    top_left: radius(radii.top_left),
                    top_right: radius(radii.top_right),
                    bottom_right: radius(radii.bottom_right),
                    bottom_left: radius(radii.bottom_left),
                };
                rounded_ground(cx, self.level, self.level.surface(&theme), corners)
            }
        };
        let mut panel = ground
            .flex()
            .flex_col()
            .flex_none()
            .h_full()
            .w(px(self.width))
            .overflow_hidden()
            .border_color(color(theme.outline_chat))
            .when(self.edge == Some(PanelEdge::Start), Styled::border_l_1)
            .when(self.edge == Some(PanelEdge::End), Styled::border_r_1)
            .children(self.header)
            .child(content)
            .children(self.footer);
        panel.style().refine(&self.style);
        panel
    }
}
