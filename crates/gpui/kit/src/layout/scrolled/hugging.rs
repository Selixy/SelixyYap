use gpui::{
    AnyElement, App, ElementId, IntoElement, ListAlignment, ListSizingBehavior, ListState,
    ParentElement, RenderOnce, Styled, Window, div, list, px,
};

use crate::{Scrollbar, ScrollbarOverlay};

const OVERDRAW: f32 = 2000.0;

type Row = Box<dyn FnMut(usize, &mut Window, &mut App) -> AnyElement>;

#[derive(IntoElement)]
pub struct HuggingList {
    id: ElementId,
    count: usize,
    row: Row,
}

impl HuggingList {
    pub fn new(
        id: impl Into<ElementId>,
        count: usize,
        row: impl FnMut(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            count,
            row: Box::new(row),
        }
    }
}

impl RenderOnce for HuggingList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let count = self.count;
        let state = window
            .use_keyed_state(self.id.clone(), cx, |_, _| {
                ListState::new(count, ListAlignment::Top, px(OVERDRAW))
            })
            .read(cx)
            .clone();
        if state.item_count() != count {
            state.reset(count);
        }
        let rows = list(state.clone(), self.row)
            .with_sizing_behavior(ListSizingBehavior::Infer)
            .min_h_0();
        div()
            .relative()
            .flex()
            .flex_col()
            .min_h_0()
            .w_full()
            .child(rows)
            .child(ScrollbarOverlay::new((self.id, "bar"), state).kind(Scrollbar::Auto))
    }
}
