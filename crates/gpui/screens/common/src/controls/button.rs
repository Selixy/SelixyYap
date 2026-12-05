use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, metrics};

use crate::ui::Ui;

pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    kind: ButtonKind,
    press: Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
) -> Button {
    let button = Button::new(id, label).kind(kind).size(ButtonSize::Sm);
    match press {
        Some(press) => button.on_click(press),
        None => button.disabled(true),
    }
}

pub fn link<S>(
    ui: Ui<'_, S>,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .cursor_pointer()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .text_color(ui.ink(|theme| theme.link))
        .hover(|style| style.underline())
        .on_click(press)
        .child(label.into())
}
