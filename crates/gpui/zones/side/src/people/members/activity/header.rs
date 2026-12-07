// En-tête du panneau Activité : titre, roue dentée des réglages et chevron de dépliage.

use std::{cell::Cell, rc::Rc};

use gpui::{
    App, ClickEvent, Div, FontWeight, InteractiveElement, ParentElement, Pixels, Point,
    SharedString, Stateful, StatefulInteractiveElement, Styled, Window, canvas, div, px,
};
use selixyyap_core::i18n::{self, tr};
use selixyyap_gpui_kit::{Glyph, Icon, channel_text, color, metrics};

pub type GearCorner = Rc<Cell<Point<Pixels>>>;

fn chevron_slot(count: usize, hidden: bool, expanded: bool, ink: gpui::Hsla) -> Option<Div> {
    if !hidden && count <= metrics::ACTIVITY_MAX_SHOWN {
        return None;
    }
    let chevron = if !hidden && expanded {
        Icon::ChevronDown
    } else {
        Icon::ChevronRight
    };
    Some(
        div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(metrics::ACTIVITY_HEADER_BUTTON))
            .h(px(metrics::SMALL_LINE_HEIGHT))
            .child(
                Glyph::new(chevron)
                    .size(metrics::ACTIVITY_HEADER_ICON)
                    .color(ink),
            ),
    )
}

fn gear(
    corner: &GearCorner,
    ink: gpui::Hsla,
    on_settings: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let measured = corner.clone();
    div()
        .id("activity-settings")
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(metrics::ACTIVITY_HEADER_BUTTON))
        .cursor_pointer()
        .on_click(move |event, window, cx| {
            cx.stop_propagation();
            on_settings(event, window, cx);
        })
        .child(
            canvas(
                move |bounds, _, _| measured.set(bounds.origin),
                |_, (), _, _| {},
            )
            .absolute()
            .size_full(),
        )
        .child(
            Glyph::new(Icon::Settings)
                .size(metrics::ACTIVITY_HEADER_ICON)
                .color(ink),
        )
}

pub fn activity_header(
    (count, hidden, expanded): (usize, bool, bool),
    corner: &GearCorner,
    on_settings: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_expand: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Stateful<Div> {
    let ink = color(channel_text(cx));
    let title: SharedString =
        i18n::fill(tr("members.activity_u_2014"), &[&count.to_string()]).into();
    div()
        .id("activity-header")
        .flex()
        .items_center()
        .w_full()
        .h(px(metrics::ACTIVITY_HEADER_HEIGHT))
        .pt(px(metrics::ACTIVITY_HEADER_TOP))
        .pb(px(metrics::SPACE_XXS))
        .pl(px(metrics::SPACE_MD))
        .pr(px(metrics::SPACE_XXS + metrics::MEMBERS_GUTTER))
        .cursor_pointer()
        .on_click(on_expand)
        .child(
            div()
                .flex_none()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .line_height(px(metrics::SMALL_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(ink)
                .child(title),
        )
        .child(gear(corner, ink, on_settings))
        .child(div().flex_1())
        .children(chevron_slot(count, hidden, expanded, ink))
}
