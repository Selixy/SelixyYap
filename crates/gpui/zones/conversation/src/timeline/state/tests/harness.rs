//! The painted list the tests scroll: 50 rows of 20px in a 100px view.
//! Shared by the cases.

use gpui::{
    AppContext, Context, Element, IntoElement, ListAlignment, ListState, Render, Styled,
    TestAppContext, VisualTestContext, Window, div, list, point, px, size,
};

pub(super) struct View(ListState);

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<'_, Self>) -> impl IntoElement {
        list(self.0.clone(), |_, _, _| div().h(px(20.0)).w_full().into_any())
            .w_full()
            .h_full()
    }
}

pub(super) fn painted(cx: &mut TestAppContext) -> (ListState, &mut VisualTestContext) {
    let cx = cx.add_empty_window();
    let state = ListState::new(50, ListAlignment::Top, px(2000.0));
    cx.draw(point(px(0.0), px(0.0)), size(px(100.0), px(100.0)), |_, cx| {
        cx.new(|_| View(state.clone()))
    });
    (state, cx)
}

pub(super) fn paint(state: &ListState, cx: &mut VisualTestContext) {
    cx.draw(point(px(0.0), px(0.0)), size(px(100.0), px(100.0)), |_, cx| {
        cx.new(|_| View(state.clone()))
    });
}

