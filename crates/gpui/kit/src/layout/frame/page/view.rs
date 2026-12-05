use gpui::{
    AnyElement, App, IntoElement, ParentElement, Refineable, RenderOnce, StyleRefinement, Styled,
    Window, div,
};

use super::Page;
use crate::{Level, color, ground, theme};

impl ParentElement for Page {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl Styled for Page {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Page {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let content = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .children(self.content);
        let row = div()
            .flex()
            .flex_1()
            .min_h_0()
            .children(self.start)
            .child(content)
            .children(self.end);
        let mut page = ground(cx, Level::Chat, theme.chat)
            .flex()
            .flex_col()
            .flex_1()
            .size_full()
            .min_w_0()
            .text_color(color(theme.text))
            .children(self.header)
            .child(row);
        page.style().refine(&self.style);
        page
    }
}
