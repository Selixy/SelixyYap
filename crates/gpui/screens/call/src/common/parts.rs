use gpui::{
    App, ClickEvent, Div, Entity, FontWeight, Hsla, InteractiveElement, ParentElement,
    SharedString, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_core::{application::Action, chat::ChatRoom, i18n::tr};
use selixyyap_gpui_kit::{Glyph, Icon, Tooltip, color, metrics, theme};
use selixyyap_gpui_session::Session;

use super::dispatch;

pub(crate) const ROUND: f32 = 56.0;
const HOVER_OPACITY: f32 = 0.85;

pub(crate) fn heading(label: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .px(px(metrics::SPACE_XS))
        .py(px(metrics::SPACE_XXS))
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .font_weight(FontWeight::BOLD)
        .text_color(color(theme(cx).muted))
        .child(label.into())
}

pub(crate) fn note(label: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .px(px(metrics::SPACE_XS))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .text_color(color(theme(cx).muted))
        .child(label.into())
}

pub(crate) fn round_button(
    id: &'static str,
    (icon, label): (Icon, &'static str),
    (ground, ink): (Hsla, Hsla),
    click: Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
) -> Stateful<Div> {
    let button = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(ROUND))
        .rounded_full()
        .bg(ground)
        .tooltip(Tooltip::text(label))
        .child(Glyph::new(icon).size(metrics::ICON).color(ink));
    match click {
        Some(click) => button
            .cursor_pointer()
            .hover(|style| style.opacity(HOVER_OPACITY))
            .on_click(click),
        None => button.opacity(metrics::DISABLED_OPACITY),
    }
}

pub(crate) fn answer_buttons(
    session: &Entity<Session>,
    room: &ChatRoom,
    incoming: bool,
    cx: &App,
) -> Div {
    let colors = theme(cx);
    let ink = color(colors.on_danger);
    let can_join = session.read(cx).state().can_join_voice(&room.id);
    let answer = |action: fn(String) -> Action| {
        let (session, room) = (session.clone(), room.id.clone());
        move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            dispatch(&session, action(room.clone()), cx);
        }
    };
    let decline = incoming.then(|| {
        round_button(
            "call-decline",
            (Icon::PhoneOff, tr("call.dm.decline")),
            (color(colors.danger), ink),
            Some(answer(Action::DeclineCall)),
        )
    });
    let label = if incoming {
        tr("common.accept")
    } else {
        tr("call.dm.join_the_call")
    };
    let accept = round_button(
        "call-accept",
        (Icon::Phone, label),
        (color(colors.live), ink),
        can_join.then(|| answer(Action::AcceptCall)),
    );
    div()
        .flex()
        .justify_center()
        .gap(px(metrics::SPACE_MD))
        .children(decline)
        .child(accept)
}
