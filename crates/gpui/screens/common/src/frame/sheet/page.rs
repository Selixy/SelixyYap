use gpui::{
    AnyElement, Div, IntoElement, ParentElement, Pixels, SharedString, Styled, div,
    prelude::FluentBuilder, px,
};
use selixyyap_gpui_kit::{Scrollbar, Scroller, metrics};

use super::{parts::bottom_bar, sheet::Layout};

pub(super) fn page(
    id: SharedString,
    column: Div,
    (layout, width): (Layout, Pixels),
    bar: Option<AnyElement>,
) -> Div {
    let content = match layout {
        Layout::Scroll => Scroller::new(id)
            .bar(Scrollbar::Auto)
            .flex_1()
            .child(
                div()
                    .w(width)
                    .pl(px(metrics::LAYER_CONTENT_INSET))
                    .child(column),
            )
            .into_any_element(),
        _ => column.into_any_element(),
    };
    div()
        .flex()
        .flex_col()
        .when(layout == Layout::Fill, |page| {
            page.flex_none()
                .w(width)
                .pl(px(metrics::LAYER_CONTENT_INSET))
        })
        .when(layout != Layout::Fill, |page| page.flex_1())
        .h_full()
        .child(content)
        .children(bar.map(|bar| bottom_bar(bar, layout, width)))
}
