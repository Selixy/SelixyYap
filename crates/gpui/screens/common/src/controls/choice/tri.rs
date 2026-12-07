use gpui::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use selixyyap_gpui_kit::{
    Glyph, Icon, danger_text_color, metrics, positive_text_color, wash_color,
};

use crate::ui::Ui;

const WIDTH: f32 = 96.0;
const HEIGHT: f32 = 28.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tri {
    Deny,
    Pass,
    Allow,
}

pub fn tri_state<S, P>(
    ui: Ui<'_, S>,
    id: impl Into<ElementId>,
    state: Tri,
    choose: Option<impl Fn(Tri) -> P>,
) -> AnyElement
where
    P: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    let id: ElementId = id.into();
    let enabled = choose.is_some();
    let inks = (
        danger_text_color(ui.cx),
        ui.ink(|theme| theme.text),
        positive_text_color(ui.cx),
    );
    let mut row = div()
        .flex()
        .flex_none()
        .w(px(WIDTH))
        .h(px(HEIGHT))
        .p(px(metrics::BORDER))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ui.ink(|theme| theme.sunken));
    for (index, (tri, icon, fill, rest)) in [
        (Tri::Deny, Icon::X, ui.ink(|theme| theme.danger), inks.0),
        (
            Tri::Pass,
            Icon::Slash,
            wash_color(metrics::CHOICE_PASS_WASH),
            inks.1,
        ),
        (Tri::Allow, Icon::Check, ui.ink(|theme| theme.live), inks.2),
    ]
    .into_iter()
    .enumerate()
    {
        let chosen = tri == state;
        let ink = if chosen {
            gpui::white()
        } else if enabled {
            rest
        } else {
            ui.ink(|theme| theme.faint)
        };
        let hover = ui.ink(|theme| theme.row_hover);
        let cell = div()
            .id((id.clone(), ["deny", "pass", "allow"][index]))
            .flex()
            .flex_1()
            .items_center()
            .justify_center()
            .h_full()
            .rounded(px(metrics::RADIUS_XS))
            .when_some(chosen.then_some(fill), |cell, fill| cell.bg(fill))
            .child(Glyph::new(icon).size(metrics::ICON_SMALL).color(ink));
        row = row.child(match &choose {
            Some(choose) => cell
                .cursor_pointer()
                .hover(move |style| style.bg(hover))
                .on_click(choose(tri))
                .into_any_element(),
            None => cell.into_any_element(),
        });
    }
    row.into_any_element()
}
