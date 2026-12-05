use std::ops::Range;

use gpui::{
    AnyElement, App, ElementId, IntoElement, RenderOnce, Styled, UniformListScrollHandle, Window,
    uniform_list,
};

use crate::{Scrollbar, ScrollbarOverlay};

type Rows = Box<dyn Fn(Range<usize>, &mut Window, &mut App) -> Vec<AnyElement>>;

#[derive(IntoElement)]
pub struct ScrolledList {
    id: ElementId,
    count: usize,
    rows: Rows,
    kind: Scrollbar,
}

impl ScrolledList {
    pub fn new<R: IntoElement>(
        id: impl Into<ElementId>,
        count: usize,
        rows: impl Fn(Range<usize>, &mut Window, &mut App) -> Vec<R> + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            count,
            rows: Box::new(move |range, window, cx| {
                rows(range, window, cx)
                    .into_iter()
                    .map(IntoElement::into_any_element)
                    .collect()
            }),
            kind: Scrollbar::Auto,
        }
    }

    pub fn kind(mut self, kind: Scrollbar) -> Self {
        self.kind = kind;
        self
    }
}

impl RenderOnce for ScrolledList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scroll = window
            .use_keyed_state(self.id.clone(), cx, |_, _| UniformListScrollHandle::new())
            .read(cx)
            .clone();
        let list = uniform_list(self.id.clone(), self.count, self.rows)
            .track_scroll(scroll.clone())
            .flex_1();
        ScrollbarOverlay::new((self.id, "bar"), scroll)
            .kind(self.kind)
            .on(list)
    }
}
