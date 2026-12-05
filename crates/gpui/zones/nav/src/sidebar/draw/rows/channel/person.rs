use gpui::{
    AnyElement, App, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_chat::{ChatContext, ChatEvent, people::Avatar};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_call::{Panel, toggle_panel};
use selixyyap_gpui_kit::{Glyph, Icon, ListItem, RichText, color, metrics, theme};

use crate::{
    common::dispatch,
    sidebar::{draw::rows::Hands, model::Person},
};

const AVATAR_SIDE: f32 = 24.0;
const RING: f32 = 2.0;
const INDENT: f32 = 40.0;

fn live(person: &Person, hands: &Hands, cx: &App) -> impl IntoElement {
    let colors = theme(cx);
    let (session, room) = (hands.session.clone(), person.room.clone());
    let user = person.id.clone();
    div()
        .id(SharedString::from(format!("voice-live-{user}")))
        .px(px(metrics::SPACE_XXS))
        .rounded(px(metrics::RADIUS_SM))
        .bg(color(colors.danger))
        .text_color(color(colors.on_danger))
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .child(SharedString::from(tr("call.layout.live").to_uppercase()))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            let (room, user) = (room.clone(), user.clone());
            dispatch(&session, Action::ShowVoicePerson { room, user }, cx);
        })
}

fn states(person: &Person, hands: &Hands, cx: &App) -> impl IntoElement {
    let muted = color(theme(cx).muted);
    let shown = [
        (person.video, Icon::Video),
        (person.muted, Icon::MicOff),
        (person.deafened, Icon::HeadphoneOff),
    ];
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .when(person.watchable, |marks| {
            marks.child(live(person, hands, cx))
        })
        .when(person.streaming && !person.watchable, |marks| {
            let own = Glyph::new(Icon::ScreenShare).size(metrics::ICON_SMALL);
            marks.child(own.color(muted))
        })
        .children(
            shown
                .into_iter()
                .filter(|(on, _)| *on)
                .map(|(_, icon)| Glyph::new(icon).size(metrics::ICON_SMALL).color(muted)),
        )
}

pub(crate) fn person_row(
    person: &Person,
    hands: &Hands,
    chat: &ChatContext,
    cx: &App,
) -> AnyElement {
    let key = format!("voice-{}-{}", person.room, person.id);
    let avatar = Avatar::new(
        SharedString::from(format!("{key}-face")),
        person.name.clone(),
        chat.clone(),
    )
    .size(AVATAR_SIDE)
    .picture(person.avatar.as_deref());
    let ring = color(theme(cx).live);
    let framed = div()
        .rounded_full()
        .border(px(RING))
        .border_color(ring.opacity(if person.speaking { 1.0 } else { 0.0 }))
        .child(avatar);
    let (chat, user) = (chat.clone(), person.id.clone());
    let (session, view) = (hands.session.clone(), hands.view.clone());
    let (room, member) = (person.room.clone(), person.id.clone());
    ListItem::new(SharedString::from(key))
        .leading(framed)
        .label(RichText::new(person.name.clone()))
        .trailing(states(person, hands, cx))
        .on_click(move |_, window, cx| chat.emit(&ChatEvent::Person(user.clone()), window, cx))
        .on_context_menu(move |event, window, cx| {
            let panel = Panel::Person {
                room: room.clone(),
                user: member.clone(),
            };
            view.update(cx, |sidebar, cx| {
                toggle_panel(sidebar, &session, (panel, event.position), window, cx);
            });
        })
        .ml(px(INDENT))
        .into_any_element()
}
