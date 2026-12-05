use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, ScrollHandle,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_expressions::RAIL_WIDTH;
use selixyyap_gpui_kit::{Scrollbar, Scroller, Tooltip, color, metrics, theme};

use crate::conversation::overlay::picker::Picker;

pub(super) const MARK: f32 = 32.0;

const BUTTON: f32 = 32.0;
const GAP: f32 = 8.0;

pub(super) fn rail(
    marks: Vec<(AnyElement, String)>,
    current: Option<usize>,
    handle: &ScrollHandle,
    cx: &Context<'_, Picker>,
) -> AnyElement {
    let theme = theme(cx);
    let (active, hover) = (color(theme.active), color(theme.hover));
    let buttons = marks.into_iter().enumerate().map(|(index, (mark, name))| {
        let button = div()
            .id(("picker-section", index))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(BUTTON))
            .rounded(px(metrics::RADIUS_XS))
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .child(mark)
            .tooltip(Tooltip::text(name))
            .on_click(cx.listener(move |picker, _, _, cx| picker.jump(index, cx)));
        if current == Some(index) {
            button.bg(active)
        } else {
            button
        }
    });
    let column = div()
        .flex()
        .flex_col()
        .items_center()
        .w_full()
        .gap(px(GAP))
        .py(px(GAP))
        .children(buttons);
    div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(RAIL_WIDTH))
        .h_full()
        .bg(color(theme.sunken))
        .child(
            Scroller::new("picker-rail")
                .bar(Scrollbar::None)
                .track(handle)
                .child(column),
        )
        .into_any_element()
}
