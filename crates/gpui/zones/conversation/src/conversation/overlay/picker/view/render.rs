use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use selixyyap_gpui_kit::Popout;

use super::{
    chrome::{search, tabs},
    parts::Parts,
};
use crate::conversation::overlay::picker::Picker;

impl Render for Picker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        if self.open.is_none() {
            return div();
        }
        self.rebuild(cx);
        let Parts { rail, grid, foot } = self.parts(cx);
        self.shelf.sweep(window, cx);
        cx.defer_in(window, Self::ask);
        let (width, height) = self.size();
        let Some(open) = &self.open else {
            return div();
        };
        let tab = open.request.tab;
        let bar = open.tabs.then(|| tabs(tab, cx));
        let middle = div()
            .flex()
            .flex_1()
            .w_full()
            .min_h_0()
            .children(rail)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .overflow_hidden()
                            .children(grid),
                    )
                    .children(foot),
            );
        let body = div()
            .flex()
            .flex_col()
            .w(px(width))
            .h(px(height))
            .overflow_hidden()
            .children(bar)
            .child(search(self, tab, cx))
            .child(middle);
        let this = cx.weak_entity();
        let popout = Popout::new("expression-picker", open.request.position)
            .anchor(open.request.anchor)
            .on_dismiss(move |window, cx| {
                this.update(cx, |picker, cx| picker.dismiss(window, cx))
                    .ok();
            })
            .child(body);
        div().child(popout)
    }
}
