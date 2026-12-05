use gpui::{
    AnyElement, App, Entity, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px,
};
use selixyyap_call::{panel_height, voice_description, who_is_here};
use selixyyap_chat::{ChatContext, people::Avatar};
use selixyyap_core::{application::Action, i18n, i18n::tr};
use selixyyap_gpui_kit::{Button, Glyph, Icon, color, metrics, theme};
use selixyyap_gpui_session::Session;

use crate::common::{answer_buttons, dispatch, joins_muted};

const BADGE: f32 = 80.0;
const BADGE_GLYPH: f32 = 38.0;
const FACE: f32 = 56.0;

fn centered() -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .size_full()
        .gap(px(metrics::SPACE_SM))
        .p(px(metrics::SPACE_LG))
        .text_center()
}

pub(super) fn join_view(session: &Entity<Session>, cx: &App) -> AnyElement {
    let muted = joins_muted(session, cx);
    let colors = theme(cx);
    let state = session.read(cx).state();
    let id = state.selected.clone().unwrap_or_default();
    let name = state.selected_room().map(|room| room.name.clone());
    let encrypted = state.preview
        || state
            .selected_room()
            .is_some_and(|room| room.call_encrypted());
    let label = if state.voice.active() {
        tr("call.switch_voice_channel")
    } else {
        tr("common.join_voice")
    };
    let badge = div()
        .flex()
        .items_center()
        .justify_center()
        .size(px(BADGE))
        .rounded_full()
        .bg(color(colors.raised))
        .child(
            Glyph::new(Icon::Volume2)
                .size(BADGE_GLYPH)
                .color(color(colors.secondary)),
        );
    let can_join = state.can_join_voice(&id);
    let session_join = session.clone();
    let join = Button::new("call-join", label)
        .disabled(!can_join)
        .on_click(move |_, _, cx| {
            dispatch(&session_join, Action::RequestJoinVoice(id.clone()), cx);
        });
    let warning = (!encrypted).then(|| {
        div()
            .text_color(color(colors.accent))
            .child(tr("call.this_channel_is_unencrypted_selixyyap_on"))
    });
    centered()
        .flex_1()
        .child(badge)
        .child(
            div()
                .text_size(px(metrics::TITLE_TEXT_SIZE))
                .font_weight(FontWeight::BOLD)
                .children(name),
        )
        .child(
            div()
                .text_color(color(colors.secondary))
                .child(voice_description(state, muted)),
        )
        .children(warning)
        .child(div().flex().child(join))
        .into_any_element()
}

pub(super) fn invite(session: &Entity<Session>, chat: ChatContext, cx: &App) -> AnyElement {
    let colors = theme(cx);
    let state = session.read(cx).state();
    let Some(room) = selixyyap_call::dm_call_shown(state) else {
        return div().into_any_element();
    };
    let faces = room.people.iter().enumerate().map(|(index, person)| {
        let id = SharedString::from(format!("call-invited-{index}"));
        Avatar::new(id, person.name.clone(), chat.clone())
            .size(FACE)
            .picture(person.avatar.as_deref())
    });
    let note = match (room.incoming, room.people.is_empty()) {
        (true, true) => tr("call.dm.incoming_call_2").to_owned(),
        (true, false) => i18n::fill(tr("call.dm.calling_you"), &[&who_is_here(&room.people)]),
        (false, _) => i18n::fill(tr("call.dm.in_the_call"), &[&who_is_here(&room.people)]),
    };
    centered()
        .h(px(panel_height(0.0, false, false)))
        .child(div().flex().gap(px(metrics::SPACE_XS)).children(faces))
        .child(div().text_color(color(colors.secondary)).child(note))
        .child(answer_buttons(session, room, room.incoming, cx))
        .into_any_element()
}
