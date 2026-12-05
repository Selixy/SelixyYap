use gpui::{
    App, Div, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    Stateful, Styled, div, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{color, metrics, theme};

pub fn thread_card(id: impl Into<ElementId>, cx: &App) -> Stateful<Div> {
    let theme = theme(cx);
    let (ground, edge) = (color(theme.raised), color(theme.active));
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_MD))
        .w_full()
        .overflow_hidden()
        .px(px(metrics::SPACE_MD))
        .py(px(metrics::SPACE_MD))
        .rounded(px(metrics::RADIUS_SM))
        .border_1()
        .border_color(color(theme.line))
        .bg(color(theme.hover))
        .cursor_pointer()
        .hover(move |style| style.bg(ground).border_color(edge))
}

pub fn thread_slot(heading: Option<SharedString>, card: impl IntoElement, cx: &App) -> Div {
    let heading = heading.map(|heading| {
        div()
            .truncate()
            .flex()
            .items_center()
            .h(px(metrics::LIST_HEADING_HEIGHT))
            .mb(px(metrics::SPACE_XS))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .font_weight(FontWeight::MEDIUM)
            .text_color(color(theme(cx).text))
            .child(heading)
    });
    div()
        .flex()
        .flex_col()
        .w_full()
        .px(px(metrics::SPACE_MD))
        .pb(px(metrics::SPACE_XS))
        .children(heading)
        .child(card)
}

pub fn loading_line(cx: &App) -> Div {
    div()
        .flex()
        .justify_center()
        .w_full()
        .p(px(metrics::SPACE_XS))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .text_color(color(theme(cx).muted))
        .child(tr("common.loading"))
}
