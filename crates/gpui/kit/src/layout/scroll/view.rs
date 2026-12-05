use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, Refineable,
    RenderOnce, ScrollHandle, StatefulInteractiveElement, StyleRefinement, Styled, Window, div,
};

use super::{Scrollbar, ScrollbarOverlay, Scroller};

impl ParentElement for Scroller {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl Styled for Scroller {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Scroller {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let handle = self.handle.unwrap_or_else(|| {
            window
                .use_keyed_state(self.id.clone(), cx, |_, _| ScrollHandle::new())
                .read(cx)
                .clone()
        });
        let bar = (self.bar != Scrollbar::None).then(|| {
            let id = ElementId::NamedChild(Box::new(self.id.clone()), "bar".into());
            ScrollbarOverlay::new(id, handle.clone()).kind(self.bar)
        });
        let mut area = div()
            .id(self.id)
            .flex_auto()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .track_scroll(&handle)
            .children(self.content);
        area.style().refine(&self.style);
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_auto()
            .min_h_0()
            .w_full()
            .child(area)
            .children(bar)
    }
}
