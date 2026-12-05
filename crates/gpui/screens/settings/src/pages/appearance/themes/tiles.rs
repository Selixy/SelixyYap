use gpui::{
    AnyElement, ClickEvent, Div, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use selixyyap_gpui_kit::{Glyph, Icon, metrics};

use crate::common::Ui;

pub(crate) const SWATCH: f32 = 48.0;
const RING: f32 = 2.0;

pub(crate) fn sub_heading(ui: Ui<'_>, words: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::NAV_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(ui.ink(|theme| theme.text))
        .child(words.into())
}

pub(super) fn grid(tiles: Vec<AnyElement>) -> Div {
    div()
        .flex()
        .flex_wrap()
        .w_full()
        .gap(px(metrics::SPACE_XS))
        .children(tiles)
}

pub(crate) fn theme_swatch(
    ui: Ui<'_>,
    id: impl Into<ElementId>,
    face: Div,
    (chosen, locked): (bool, bool),
    press: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> AnyElement {
    let ring = if chosen {
        ui.ink(|theme| theme.accent)
    } else {
        ui.ink(|theme| theme.outline_chat)
    };
    div()
        .id(id)
        .relative()
        .flex_none()
        .size(px(SWATCH))
        .overflow_hidden()
        .rounded(px(metrics::RADIUS_SM))
        .border(px(RING))
        .border_color(ring)
        .cursor_pointer()
        .on_click(press)
        .child(face.size_full())
        .when(chosen, |tile| {
            tile.child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(metrics::ICON))
                            .rounded(px(metrics::ICON))
                            .bg(ui.ink(|theme| theme.accent))
                            .child(
                                Glyph::new(Icon::Check)
                                    .size(metrics::ICON_SMALL)
                                    .color(ui.ink(|theme| theme.on_accent)),
                            ),
                    ),
            )
        })
        .when(locked, |tile| {
            tile.child(
                div()
                    .absolute()
                    .top(px(metrics::SPACE_XXS))
                    .right(px(metrics::SPACE_XXS))
                    .child(
                        Glyph::new(Icon::Lock)
                            .size(metrics::ICON_SMALL)
                            .color(ui.ink(|theme| theme.text)),
                    ),
            )
        })
        .into_any_element()
}
