use gpui::{
    AnyElement, App, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled,
    div, px,
};
use selixyyap_call::{ringing, switch_prompt, who_is_here};
use selixyyap_chat::{ChatContext, people::Avatar};
use selixyyap_core::{application::Action, i18n, i18n::tr};
use selixyyap_gpui_kit::{
    Button, ButtonKind, Modal, RichText, color, floating_surface, metrics, theme,
};
use selixyyap_gpui_session::Session;

use crate::common::{answer_buttons, dispatch, joins_muted};

const WIDTH: f32 = 300.0;
const TOP: f32 = 64.0;
const FACE: f32 = 72.0;

pub(super) fn incoming(
    session: &Entity<Session>,
    chat: ChatContext,
    cx: &App,
) -> Option<AnyElement> {
    let state = session.read(cx).state();
    let room = ringing(state).find(|room| state.selected.as_ref() != Some(&room.id))?;
    let detail = if room.person.is_some() || room.people.is_empty() {
        tr("call.dm.incoming_call").to_owned()
    } else {
        i18n::fill(tr("call.dm.calling"), &[&who_is_here(&room.people)])
    };
    let face = Avatar::new("call-incoming-face", room.name.clone(), chat)
        .size(FACE)
        .picture(room.avatar.as_deref());
    let name = div()
        .max_w_full()
        .truncate()
        .text_size(px(metrics::TITLE_TEXT_SIZE))
        .font_weight(FontWeight::BOLD)
        .child(RichText::new(room.name.clone()));
    let secondary = color(theme(cx).secondary);
    let card = floating_surface(cx)
        .occlude()
        .flex()
        .flex_col()
        .items_center()
        .w(px(WIDTH))
        .p(px(metrics::SPACE_MD))
        .gap(px(metrics::SPACE_XS))
        .child(face)
        .child(name)
        .child(div().text_center().text_color(secondary).child(detail))
        .child(answer_buttons(session, room, true, cx));
    let placed = div()
        .absolute()
        .top(px(TOP))
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .child(card);
    Some(placed.into_any_element())
}

pub(super) fn switch(session: &Entity<Session>, cx: &App) -> Option<AnyElement> {
    let muted = joins_muted(session, cx);
    let prompt = switch_prompt(session.read(cx).state(), muted)?;
    let (title, confirm) = if prompt.joins {
        (tr("call.dm.watch_stream"), tr("common.join"))
    } else {
        (
            tr("call.dm.switch_voice_channel"),
            tr("call.dm.switch_channel"),
        )
    };
    let button = |id: &'static str, label, kind, action: fn() -> Action| {
        let session = session.clone();
        Button::new(id, label)
            .kind(kind)
            .on_click(move |_, _, cx| dispatch(&session, action(), cx))
    };
    let cancelled = session.clone();
    let modal = Modal::new("call-switch")
        .title(title)
        .subtitle(prompt.text)
        .footer(button(
            "call-switch-cancel",
            tr("common.cancel"),
            ButtonKind::Secondary,
            || Action::CancelVoiceSwitch,
        ))
        .footer(button(
            "call-switch-confirm",
            confirm,
            ButtonKind::Primary,
            || Action::ConfirmVoiceSwitch,
        ))
        .on_dismiss(move |_, cx| dispatch(&cancelled, Action::CancelVoiceSwitch, cx));
    Some(modal.into_any_element())
}
