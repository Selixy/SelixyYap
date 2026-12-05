use gpui::{
    App, Div, Entity, FontWeight, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_chat::{ChatContext, Surface, people::Avatar};
use selixyyap_core::{
    application::Action,
    chat::{ListedThread, ThreadPerson},
    clock,
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::{Glyph, Icon, RichText, color, metrics, rgb_color, theme};
use selixyyap_gpui_session::Session;

use super::state::Entry;
use crate::threads::common::{Opens, opening, prefetching, thread_card, thread_slot};

const FACE: f32 = 24.0;
const OWNER_FACE: f32 = 16.0;
const OVERLAP: f32 = 6.0;

fn person(person: &ThreadPerson, lead: Option<(&'static str, Avatar)>, cx: &App) -> Div {
    let theme = theme(cx);
    let ink = person.color.map_or(color(theme.secondary), rgb_color);
    let lead = lead.map(|(words, face)| {
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(metrics::SPACE_XS))
            .child(face)
            .child(words)
    });
    div()
        .flex()
        .items_center()
        .min_w_0()
        .gap(px(metrics::SPACE_XXS))
        .text_color(color(theme.text))
        .children(lead)
        .child(
            div()
                .flex_none()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(ink)
                .child(person.name.clone()),
        )
}

fn line(thread: &ListedThread, twelve_hour: bool, chat: &ChatContext, cx: &App) -> Div {
    let theme = theme(cx);
    let (at, now) = (thread.active_ms / 1000, clock::now_ms() / 1000);
    let time = clock::sent(at, now, twelve_hour, false);
    let said = match (&thread.recent, &thread.owner, thread.archived) {
        (Some(recent), _, false) => div()
            .flex()
            .min_w_0()
            .child(person(&recent.author, None, cx))
            .child(div().flex_none().child(": "))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .child(RichText::new(recent.text.clone())),
            ),
        (_, Some(owner), true) => {
            let id = SharedString::from(format!("thread-owner-{}", thread.room));
            let face = Avatar::new(id, "", chat.clone())
                .size(OWNER_FACE)
                .picture(Some(&owner.avatar));
            person(owner, Some((tr("header_popovers.started_by"), face)), cx).flex_none()
        }
        _ => div()
            .min_w_0()
            .truncate()
            .child(tr("header_popovers.no_recent_messages")),
    };
    let ago = match thread.archived {
        true => fill(tr("header_popovers.last_active"), &[&time]),
        false => time,
    };
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .text_color(color(theme.secondary))
        .child(said)
        .child(
            div()
                .flex_none()
                .text_color(color(theme.muted))
                .child("\u{2022}"),
        )
        .child(div().min_w_0().truncate().child(ago))
}

fn faces(thread: &ListedThread, chat: &ChatContext) -> Option<Div> {
    if thread.member_avatars.is_empty() {
        return None;
    }
    let avatars = thread
        .member_avatars
        .iter()
        .enumerate()
        .map(|(index, url)| {
            let id = SharedString::from(format!("thread-face-{}-{index}", thread.room));
            let face = Avatar::new(id, "", chat.clone())
                .size(FACE)
                .picture(Some(url));
            let overlap = if index == 0 { 0.0 } else { -OVERLAP };
            div().ml(px(overlap)).child(face)
        });
    Some(div().flex().flex_none().items_center().children(avatars))
}

pub(super) fn entry(found: &Entry, session: &Entity<Session>, cx: &App) -> Div {
    let thread = &found.thread;
    let twelve_hour = session.read(cx).twelve_hour();
    let chat = Session::chat(session, Surface::default(), cx);
    let lock = thread.private.then(|| {
        Glyph::new(Icon::Lock)
            .size(metrics::ICON_SMALL)
            .color(color(theme(cx).muted))
    });
    let name = div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .children(lock)
        .child(
            div()
                .min_w_0()
                .truncate()
                .line_height(px(metrics::ICON_MEDIUM))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color(theme(cx).text))
                .child(RichText::new(thread.name.clone())),
        );
    let words = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(name)
        .child(line(thread, twelve_hour, &chat, cx));
    let close: fn() -> Action = || Action::ShowThreads(false);
    let id = SharedString::from(thread.room.clone());
    let card = thread_card(id, cx)
        .on_hover(prefetching(session, thread.room.clone()))
        .on_click(opening(
            session,
            thread.room.clone(),
            Opens::InPlace,
            Some(close),
        ))
        .child(words)
        .children(faces(thread, &chat));
    thread_slot(found.heading.clone(), card.into_any_element(), cx)
}
