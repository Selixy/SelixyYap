use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, ParentElement,
    Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_core::application::{DEFAULT_ROLE_COLOR, ROLE_COLORS, RoleInput};
use selixyyap_gpui_kit::{Glyph, Icon, metrics};
use selixyyap_server_settings::role_colour;

use crate::{
    common::{Ui, entry, line},
    pages::server::people::roles::{Edit, HEX, send_role},
};

const SWATCH: f32 = 20.0;
const GAP: f32 = 10.0;
const DEFAULT: (f32, f32) = (66.0, 50.0);
const CUSTOM: f32 = 50.0;
const FIELD: f32 = 110.0;
const ROW: usize = 10;

fn swatch(
    id: impl Into<ElementId>,
    colour: u32,
    (width, height, tick): (f32, f32, f32),
    chosen: bool,
) -> Stateful<Div> {
    let mark = chosen.then(|| Glyph::new(Icon::Check).size(tick).color(gpui::white()));
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(width))
        .h(px(height))
        .rounded(px(metrics::RADIUS_XS))
        .bg(gpui::rgb(colour))
        .children(mark)
}

fn pressable(
    swatch: Stateful<Div>,
    press: Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
) -> AnyElement {
    match press {
        Some(press) => swatch.cursor_pointer().on_click(press).into_any_element(),
        None => swatch.into_any_element(),
    }
}

fn picks(ui: Ui<'_>, (row, colours): (usize, &[u32]), colour: u32, editable: bool) -> Div {
    let mut line = div().flex().gap(px(GAP));
    for (index, picked) in colours.iter().copied().enumerate() {
        let dot = swatch(
            ("role-colour", row * ROW + index),
            picked,
            (SWATCH, SWATCH, metrics::ICON_SMALL),
            colour == picked,
        );
        let press = editable.then(|| send_role(ui, RoleInput::Color(picked)));
        line = line.child(pressable(dot, press));
    }
    line
}

pub(super) fn role_colours(ui: Ui<'_>, edit: &Edit<'_>) -> AnyElement {
    let (colour, editable) = (edit.draft.color, edit.editable);
    let is_default = colour == 0 || colour == DEFAULT_ROLE_COLOR;
    let custom = !is_default && !ROLE_COLORS.contains(&colour);
    let default = swatch(
        "role-colour-default",
        DEFAULT_ROLE_COLOR,
        (DEFAULT.0, DEFAULT.1, metrics::ICON_MEDIUM),
        is_default,
    );
    let default_press = editable.then(|| send_role(ui, RoleInput::Color(DEFAULT_ROLE_COLOR)));
    let grid = div()
        .flex()
        .flex_col()
        .gap(px(GAP))
        .child(picks(ui, (0, &ROLE_COLORS[..ROW]), colour, editable))
        .child(picks(ui, (1, &ROLE_COLORS[ROW..]), colour, editable));
    let current = swatch(
        "role-colour-custom",
        role_colour(colour),
        (CUSTOM, CUSTOM, metrics::ICON_MEDIUM),
        custom,
    );
    let shown = format!("#{:06x}", role_colour(colour));
    line()
        .gap(px(GAP))
        .child(pressable(default, default_press))
        .child(grid)
        .child(current)
        .child(
            div()
                .w(px(FIELD))
                .child(entry(ui, (HEX, &edit.draft.id), &shown, editable)),
        )
        .into_any_element()
}
