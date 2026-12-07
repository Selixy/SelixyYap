use gpui::{
    AnyElement, App, ClickEvent, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Glyph, Icon, metrics};

use crate::common::{Ui, control_item, note};

const TILE: f32 = 48.0;

fn related_heading(ui: Ui<'_>) -> AnyElement {
    div()
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::NAV_LINE_HEIGHT))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(ui.ink(|theme| theme.secondary))
        .child(tr("settings.related_settings"))
        .into_any_element()
}

fn related_row(
    ui: Ui<'_>,
    id: &'static str,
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
    let chevron = Glyph::new(Icon::ChevronLargeRight)
        .size(metrics::ICON)
        .color(ui.ink(|theme| theme.secondary));
    control_item(
        ui,
        (id, true),
        Some(tile.into_any_element()),
        title,
        vec![note(ui, about).into_any_element()],
        chevron.into_any_element(),
    )
    .on_click(press)
    .into_any_element()
}

pub(crate) fn related_block(
    ui: Ui<'_>,
    id: &'static str,
    shown: (Icon, SharedString, SharedString),
    press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(metrics::SPACE_SM))
        .child(related_heading(ui))
        .child(related_row(ui, id, shown, press))
        .into_any_element()
}
