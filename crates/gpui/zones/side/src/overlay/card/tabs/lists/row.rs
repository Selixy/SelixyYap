use gpui::{AnyElement, Div, FontWeight, ParentElement, Styled, div, px};
use selixyyap_gpui_kit::metrics;

pub(super) fn row(face: AnyElement, name: AnyElement, under: Option<Div>) -> Div {
    let name = div()
        .flex()
        .min_w_0()
        .line_height(px(metrics::PROFILE_MUTUAL_NAME_LINE))
        .font_weight(FontWeight::MEDIUM)
        .child(name);
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(metrics::PROFILE_MUTUAL_ROW))
        .gap(px(metrics::PROFILE_MUTUAL_TEXT_GAP))
        .px(px(metrics::SPACE_XXS))
        .child(face)
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .child(name)
                .children(under),
        )
}
