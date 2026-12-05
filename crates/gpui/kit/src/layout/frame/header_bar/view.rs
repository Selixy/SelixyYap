use gpui::{
    AnyElement, App, Corners, IntoElement, ParentElement, Refineable, RenderOnce, StyleRefinement, Styled,
    Window, div, px,
};

use super::{HeaderBar, title::title_block};
use crate::{Glyph, color, framed_ground, metrics, theme};

impl HeaderBar {
    pub fn tool(mut self, tool: impl IntoElement) -> Self {
        self.tools.push(tool.into_any_element());
        self
    }
}

impl ParentElement for HeaderBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl Styled for HeaderBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for HeaderBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let icon = self
            .icon
            .map(|icon| {
                Glyph::new(icon)
                    .size(metrics::ICON_MEDIUM)
                    .color(color(theme.muted))
            });
        let toolbar = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(metrics::SPACE_XS))
            .children(self.tools);
        let mut bar = framed_ground(
            cx,
            self.level,
            self.level.surface(&theme),
            Corners::default(),
            [0.0, 0.0, metrics::BORDER, 0.0],
        )
            .flex()
            .flex_none()
            .items_center()
            .w_full()
            .h(px(metrics::HEADER_HEIGHT))
            .px(px(metrics::SPACE_MD))
            .gap(px(metrics::SPACE_XS))
            .border_b_1()
            .border_color(color(theme.outline_chat))
            .text_color(color(theme.text))
            .children(icon)
            .children(self.leading)
            .child(title_block(
                self.title,
                (self.subtitle, self.undivided, self.controls),
                cx,
            ))
            .children(self.content)
            .child(toolbar);
        bar.style().refine(&self.style);
        bar
    }
}
