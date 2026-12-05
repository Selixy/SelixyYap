use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, Hsla, InteractiveElement, IntoElement,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use selixyyap_gpui_kit::metrics;

use super::{checkbox, link};
use crate::{
    parts::{line, note, stack},
    ui::Ui,
};

pub struct Shown {
    pub title: SharedString,
    pub about: SharedString,
}

pub struct Row {
    pub title: SharedString,
    pub about: Option<SharedString>,
    pub colour: Option<Hsla>,
    pub chosen: bool,
}

pub fn card<S>(
    ui: Ui<'_, S>,
    id: impl Into<ElementId>,
    shown: Shown,
    modify: SharedString,
    press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    body: Option<AnyElement>,
) -> AnyElement {
    let id: ElementId = id.into();
    let head = line()
        .gap(px(metrics::SPACE_MD))
        .child(
            stack()
                .flex_1()
                .min_w_0()
                .gap(px(0.0))
                .child(
                    div()
                        .text_size(px(metrics::SMALL_TEXT_SIZE))
                        .line_height(px(metrics::SMALL_LINE_HEIGHT))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(ui.ink(|theme| theme.text))
                        .child(shown.title),
                )
                .child(note(ui, shown.about)),
        )
        .child(link(ui, (id.clone(), "modify"), modify, press));
    stack()
        .p(px(metrics::SPACE_SM))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ui.ink(|theme| theme.raised))
        .child(head)
        .children(body)
        .into_any_element()
}

pub fn options(rows: Vec<AnyElement>) -> AnyElement {
    stack()
        .pt(px(metrics::SPACE_SM))
        .gap(px(metrics::SPACE_XS))
        .children(rows)
        .into_any_element()
}

pub fn bar_row<S>(
    ui: Ui<'_, S>,
    id: impl Into<ElementId>,
    row: Row,
    press: Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
) -> AnyElement {
    let hover = ui.ink(|theme| theme.row_hover);
    let words = stack()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .line_height(px(metrics::SMALL_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(ui.ink(|theme| theme.text))
                .child(row.title),
        )
        .children(row.about.map(|about| note(ui, about)));
    let base = line()
        .id(id)
        .p(px(metrics::SPACE_SM))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ui.ink(|theme| theme.raised))
        .when_some(row.colour, |card, colour| {
            card.border_l(px(metrics::CHOICE_BAR_WIDTH)).border_color(colour)
        })
        .child(words)
        .child(checkbox(ui, row.chosen, true));
    match press {
        Some(press) => base
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .on_click(press)
            .into_any_element(),
        None => base.opacity(metrics::DISABLED_OPACITY).into_any_element(),
    }
}
