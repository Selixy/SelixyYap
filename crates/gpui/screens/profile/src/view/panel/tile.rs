use gpui::{
    App, ClickEvent, Div, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    SharedString, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_gpui_kit::{color, metrics, theme};

pub fn tile(
    id: impl Into<ElementId>,
    size: (f32, f32),
    press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Stateful<Div> {
    div()
        .id(id.into())
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(size.0))
        .h(px(size.1))
        .overflow_hidden()
        .rounded(px(metrics::RADIUS_SM))
        .bg(color(theme(cx).raised))
        .cursor_pointer()
        .on_click(press)
}

pub fn section(title: impl Into<SharedString>, content: impl IntoElement, cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_XS))
        .child(
            div()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .line_height(px(metrics::SMALL_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color(theme(cx).text))
                .child(title.into()),
        )
        .child(content)
}

pub fn row() -> Div {
    div().flex().gap(px(metrics::SPACE_XS))
}
