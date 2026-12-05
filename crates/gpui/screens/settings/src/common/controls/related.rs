use gpui::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_gpui_kit::{Glyph, Icon, metrics};

use crate::common::{Ui, line, note, setting_label, stack};

const TILE: f32 = 48.0;

pub(crate) fn related_heading(ui: Ui<'_>, words: impl Into<SharedString>) -> AnyElement {
    div()
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::LINE_HEIGHT))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(ui.ink(|theme| theme.secondary))
        .child(words.into())
        .into_any_element()
}

pub(crate) fn related_row(
    ui: Ui<'_>,
    id: impl Into<ElementId>,
    (icon, title, about): (Icon, SharedString, SharedString),
    press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let tile = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(TILE))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ui.ink(|theme| theme.raised))
        .child(
            Glyph::new(icon)
                .size(metrics::ICON)
                .color(ui.ink(|theme| theme.text)),
        );
    let words = stack()
        .flex_1()
        .min_w_0()
        .gap(px(0.))
        .child(setting_label(ui, title))
        .child(note(ui, about));
    line()
        .id(id)
        .gap(px(metrics::SPACE_MD))
        .cursor_pointer()
        .on_click(press)
        .child(tile)
        .child(words)
        .child(
            Glyph::new(Icon::ChevronRight)
                .size(metrics::ICON)
                .color(ui.ink(|theme| theme.text)),
        )
        .into_any_element()
}
