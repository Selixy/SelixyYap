use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, ParentElement,
    Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_core::application::RoleInput;
use selixyyap_gpui_kit::{Glyph, Icon, metrics};

use crate::common::Ui;
use crate::pages::server::people::roles::send_role;

pub(super) const ROW: usize = 10;

pub(super) fn swatch(
    id: impl Into<ElementId>,
    colour: u32,
    (width, height, tick): (f32, f32, f32),
    chosen: bool,
) -> Stateful<Div> {
    let mark = chosen.then(|| {
        Glyph::new(Icon::Check)
            .size(tick)
            .color(gpui::white())
    });
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(width))
        .h(px(height))
        .rounded(px(metrics::RADIUS_SM))
        .bg(gpui::rgb(colour))
        .children(mark)
}

pub(super) fn pressable(
    swatch: Stateful<Div>,
    press: Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
) -> AnyElement {
    match press {
        Some(press) => swatch
            .cursor_pointer()
            .on_click(press)
            .into_any_element(),
        None => swatch.into_any_element(),
    }
}

pub(super) fn picks(
    ui: Ui<'_>,
    (row, colours): (usize, &[u32]),
    colour: u32,
    editable: bool,
) -> Div {
    let mut line = div()
        .flex()
        .gap(px(metrics::ROLE_SWATCH_GAP));
    for (index, picked) in colours.iter().copied().enumerate() {
        let dot = swatch(
            ("role-colour", row * ROW + index),
            picked,
            (metrics::ROLE_SWATCH, metrics::ROLE_SWATCH, metrics::ICON_SMALL),
            colour == picked,
        );
        let press = editable.then(|| send_role(ui, RoleInput::Color(picked)));
        line = line.child(pressable(dot, press));
    }
    line
}
