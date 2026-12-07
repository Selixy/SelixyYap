use gpui::{
    AnyElement, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    Stateful, Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_gpui_kit::{Separator, metrics};

use super::note;
use crate::ui::{CONTROL_ITEM_RADIUS, DESCRIPTION_MAX_WIDTH, ROW_MIN_HEIGHT, ROW_PAD, Ui};

const DIVIDED_GAP: f32 = 8.0;

pub fn setting_label<S>(ui: Ui<'_, S>, words: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::NAV_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .text_color(ui.ink(|theme| theme.text))
        .child(words.into())
}

pub fn described<S>(ui: Ui<'_, S>, words: impl Into<SharedString>) -> Vec<AnyElement> {
    vec![
        note(ui, words)
            .max_w(px(DESCRIPTION_MAX_WIDTH))
            .into_any_element(),
    ]
}

pub fn setting_row<S>(
    ui: Ui<'_, S>,
    label: impl Into<SharedString>,
    under: Vec<AnyElement>,
    trailing: Option<AnyElement>,
) -> AnyElement {
    let described = !under.is_empty();
    let words = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(metrics::SPACE_XXS))
        .child(setting_label(ui, label))
        .children(under);
    div()
        .flex()
        .when(described, |row| row.items_start())
        .when(!described, |row| row.items_center())
        .justify_between()
        .w_full()
        .min_h(px(ROW_MIN_HEIGHT))
        .py(px(ROW_PAD))
        .gap(px(metrics::SPACE_LG))
        .child(words)
        .children(trailing)
        .into_any_element()
}

pub fn control_item<S>(
    ui: Ui<'_, S>,
    (id, clickable): (&'static str, bool),
    leading: Option<AnyElement>,
    label: impl Into<SharedString>,
    under: Vec<AnyElement>,
    trailing: AnyElement,
) -> Stateful<Div> {
    let words = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(metrics::SPACE_XXS))
        .child(setting_label(ui, label))
        .children(under);
    let hover = ui.ink(|theme| theme.hover);
    div()
        .id(id)
        .flex()
        .items_center()
        .min_h(px(ROW_MIN_HEIGHT))
        .mx(px(-metrics::SPACE_SM))
        .p(px(metrics::SPACE_SM))
        .gap(px(metrics::SPACE_SM))
        .rounded(px(CONTROL_ITEM_RADIUS))
        .when(clickable, |item| {
            item.cursor_pointer().hover(move |style| style.bg(hover))
        })
        .children(leading)
        .child(words)
        .child(trailing)
}

pub fn divided(rows: Vec<AnyElement>) -> AnyElement {
    let last = rows.len().saturating_sub(1);
    let mut list = div().flex().flex_col().w_full().gap(px(DIVIDED_GAP));
    for (index, row) in rows.into_iter().enumerate() {
        list = list.child(row);
        if index < last {
            list = list.child(Separator::horizontal());
        }
    }
    list.into_any_element()
}
