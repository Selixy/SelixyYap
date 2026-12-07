use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement, SharedString,
    Styled, Window, div, px,
};
use selixyyap_gpui_kit::{Icon, NavItem, Separator, metrics};

use crate::ui::Ui;

pub fn nav_heading<S>(ui: Ui<'_, S>, words: impl Into<SharedString>) -> AnyElement {
    div()
        .px(px(metrics::SPACE_XS))
        .py(px(metrics::SPACE_XS))
        .truncate()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .text_color(ui.ink(|theme| theme.secondary))
        .child(words.into())
        .into_any_element()
}

pub fn nav_line() -> AnyElement {
    div()
        .px(px(metrics::SPACE_XS))
        .py(px(metrics::SPACE_XS))
        .child(Separator::horizontal().subtle())
        .into_any_element()
}

pub fn nav_page<S>(
    ui: Ui<'_, S>,
    id: impl Into<ElementId>,
    page: (&'static str, bool, bool),
    press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    nav_page_with(ui, id, page, None, press)
}

pub fn nav_page_with<S>(
    _ui: Ui<'_, S>,
    id: impl Into<ElementId>,
    (words, selected, danger): (&'static str, bool, bool),
    icon: Option<Icon>,
    press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let item = NavItem::new(id, words)
        .selected(selected)
        .danger(danger)
        .on_click(press);
    let item = match icon {
        Some(icon) => item.icon(icon).into_any_element(),
        None => item.into_any_element(),
    };
    div()
        .pb(px(metrics::LAYER_NAV_GAP))
        .child(item)
        .into_any_element()
}
