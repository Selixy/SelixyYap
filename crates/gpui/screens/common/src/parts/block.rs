use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_gpui_kit::metrics;

use super::note;
use crate::ui::{ROW_GAP, TITLE_ROWS_GAP, Ui};

fn title_bar<S>(ui: Ui<'_, S>, title: SharedString, action: Option<AnyElement>) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(px(metrics::DISPLAY_TEXT_SIZE))
                .line_height(px(metrics::DISPLAY_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(ui.ink(|theme| theme.text))
                .child(title),
        )
        .children(action)
}

fn column(rows: Vec<AnyElement>) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(ROW_GAP))
        .children(rows)
}

pub fn page_section<S>(
    ui: Ui<'_, S>,
    title: impl Into<SharedString>,
    rows: Vec<AnyElement>,
) -> AnyElement {
    page_section_with(ui, title, None, rows)
}

pub fn page_section_with<S>(
    ui: Ui<'_, S>,
    title: impl Into<SharedString>,
    action: Option<AnyElement>,
    rows: Vec<AnyElement>,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .w_full()
        .child(title_bar(ui, title.into(), action))
        .child(column(rows).pt(px(TITLE_ROWS_GAP)))
        .into_any_element()
}

pub fn page_section_about<S>(
    ui: Ui<'_, S>,
    title: impl Into<SharedString>,
    about: impl Into<SharedString>,
    rows: Vec<AnyElement>,
) -> AnyElement {
    let head = div()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_XXS))
        .child(title_bar(ui, title.into(), None))
        .child(note(ui, about));
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(metrics::SPACE_MD))
        .child(head)
        .child(column(rows))
        .into_any_element()
}
