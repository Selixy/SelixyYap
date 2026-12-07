// The round button after the servers that opens the join dialog.
use gpui::{
    AnyElement, App, Entity, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};
use selixyyap_gpui_session::Session;
use selixyyap_nav::Marks;

use super::cell::{Cell, cell};
use crate::{common::dispatch, rail::Rail};

const ADD_ID: &str = "rail-add";

pub(crate) fn add_row(
    session: &Entity<Session>,
    view: &Entity<Rail>,
    hovered: bool,
    cx: &App,
) -> AnyElement {
    let colors = theme(cx);
    let (ground, ink) = if hovered {
        (colors.live, colors.on_accent)
    } else {
        (colors.raised, colors.live)
    };
    let face = div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(color(ground))
        .child(Glyph::new(Icon::Plus).color(color(ink)))
        .into_any_element();
    let shown = Cell {
        id: ADD_ID.into(),
        tip: tr("rail.add_a_server").into(),
        rows: Vec::new(),
        side: metrics::RAIL_ICON,
        inset: 0.0,
        marks: Marks::default(),
        face,
        hovered,
        points: false,
    };
    let (session, watcher) = (session.clone(), view.clone());
    cell(shown, cx)
        .on_hover(move |over, _, cx| {
            watcher.update(cx, |rail, cx| rail.hover(ADD_ID, *over, cx));
        })
        .on_click(move |_, _, cx| dispatch(&session, Action::OpenJoinServer, cx))
        .into_any_element()
}

pub(crate) const fn add_id() -> &'static str {
    ADD_ID
}
