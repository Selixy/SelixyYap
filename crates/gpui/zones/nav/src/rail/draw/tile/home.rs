use gpui::{App, Entity, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px};
use selixyyap_core::{
    application::{Action, Navigation},
    i18n::tr,
};
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};
use selixyyap_gpui_session::Session;
use selixyyap_nav::Marks;

use super::cell::{Cell, cell};
use crate::common::dispatch;
use crate::rail::Rail;

const HOME_ID: &str = "rail-home";
const UNSELECTED_ALPHA: f32 = 0.2;

pub(crate) fn home_button(
    session: &Entity<Session>,
    view: &Entity<Rail>,
    marks: &Marks,
    hovered: bool,
    cx: &App,
) -> impl IntoElement {
    let watcher = view.clone();
    let colors = theme(cx);
    let (ground, ink) = if marks.selected {
        (colors.accent, colors.on_accent)
    } else {
        (colors.muted, colors.text)
    };
    let face = div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(metrics::RADIUS_MD))
        .bg(if marks.selected {
            color(ground)
        } else {
            color(ground).opacity(UNSELECTED_ALPHA)
        })
        .child(Glyph::new(Icon::Logo).color(color(ink)))
        .into_any_element();
    let shown = Cell {
        id: HOME_ID.into(),
        tip: tr("rail.direct_messages").into(),
        rows: Vec::new(),
        side: metrics::RAIL_ICON,
        inset: 0.0,
        marks: *marks,
        face,
        hovered,
        points: true,
    };
    let session = session.clone();
    cell(shown, cx)
        .flex_none()
        .on_hover(move |over, _, cx| {
            watcher.update(cx, |rail, cx| rail.hover(HOME_ID, *over, cx));
        })
        .on_click(move |_, _, cx| {
            dispatch(&session, Action::Navigate(Navigation::DirectMessages), cx);
        })
}
