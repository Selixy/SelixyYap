use gpui::{Div, InteractiveElement, IntoElement, ParentElement, SharedString, Styled, div};

pub(crate) fn reveal(group: &SharedString, child: impl IntoElement) -> Div {
    div()
        .opacity(0.0)
        .group_hover(group.clone(), |style| style.opacity(1.0))
        .child(child)
}
