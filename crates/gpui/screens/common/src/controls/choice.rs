use gpui::{
    AnyElement, App, ClickEvent, ElementId, Hsla, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use selixyyap_gpui_kit::{Glyph, Icon, metrics};

use crate::{
    parts::{label, line, note, stack},
    ui::{DOT, RADIO_SIDE, Ui},
};

const RADIO_DOT: f32 = 8.0;
const RADIO_PAD: f32 = 2.0;

pub struct Choice {
    pub title: SharedString,
    pub about: Option<SharedString>,
    pub colour: Option<Hsla>,
    pub chosen: bool,
}

pub fn checkbox<S>(ui: Ui<'_, S>, chosen: bool, round: bool) -> gpui::Div {
    let side = px(if round { RADIO_SIDE } else { metrics::ICON });
    let radius = if round { side } else { px(metrics::RADIUS_XS) };
    let mark = if round {
        div()
            .size(px(RADIO_DOT))
            .rounded(px(RADIO_DOT))
            .bg(ui.ink(|theme| theme.on_accent))
            .into_any_element()
    } else {
        Glyph::new(Icon::Check)
            .size(metrics::ICON_SMALL)
            .color(ui.ink(|theme| theme.on_accent))
            .into_any_element()
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(side)
        .rounded(radius)
        .border(px(metrics::BORDER_STRONG))
        .border_color(ui.ink(|theme| theme.muted))
        .when(chosen, |check| {
            check
                .bg(ui.ink(|theme| theme.accent))
                .border_color(ui.ink(|theme| theme.accent))
                .child(mark)
        })
}

pub fn choice<S>(
    ui: Ui<'_, S>,
    id: impl Into<ElementId>,
    shown: Choice,
    press: Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
) -> AnyElement {
    option(ui, id, shown, press, true)
}

pub fn radio<S>(
    ui: Ui<'_, S>,
    id: impl Into<ElementId>,
    shown: Choice,
    press: Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
) -> AnyElement {
    option(ui, id, shown, press, false)
}

fn option<S>(
    ui: Ui<'_, S>,
    id: impl Into<ElementId>,
    shown: Choice,
    press: Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
    boxed: bool,
) -> AnyElement {
    let hover = ui.ink(|theme| theme.row_hover);
    let dot = shown
        .colour
        .map(|colour| div().flex_none().size(px(DOT)).rounded(px(DOT)).bg(colour));
    let words = stack()
        .flex_1()
        .child(line().children(dot).child(label(ui, shown.title)))
        .children(shown.about.map(|about| note(ui, about)));
    let card = line()
        .id(id)
        .when(boxed, |card| {
            card.p(px(metrics::SPACE_SM))
                .rounded(px(metrics::RADIUS_SM))
                .bg(ui.ink(|theme| theme.raised))
        })
        .when(!boxed, |card| {
            card.gap(px(metrics::SPACE_XS)).py(px(RADIO_PAD))
        })
        .child(checkbox(ui, shown.chosen, true))
        .child(words);
    match press {
        Some(press) => card
            .cursor_pointer()
            .when(boxed, |card| card.hover(move |style| style.bg(hover)))
            .on_click(press)
            .into_any_element(),
        None => card.opacity(metrics::DISABLED_OPACITY).into_any_element(),
    }
}

const WIDTH: f32 = 108.0;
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
    let mut row = div()
        .flex()
        .flex_none()
        .w(px(WIDTH))
        .h(px(HEIGHT))
        .p(px(metrics::BORDER))
        .rounded(px(metrics::RADIUS_SM))
        .border(px(metrics::BORDER))
        .border_color(ui.ink(|theme| theme.line));
    for (index, (tri, icon, fill)) in [
        (Tri::Deny, Icon::X, ui.ink(|theme| theme.danger)),
        (Tri::Pass, Icon::Slash, ui.ink(|theme| theme.faint)),
        (Tri::Allow, Icon::Check, ui.ink(|theme| theme.live)),
    ]
    .into_iter()
    .enumerate()
    {
        let chosen = tri == state;
        let ink = if chosen {
            gpui::white()
        } else if enabled {
            ui.ink(|theme| theme.secondary)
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
