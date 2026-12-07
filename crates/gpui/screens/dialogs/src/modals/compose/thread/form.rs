use gpui::{Context, Entity, ParentElement, div};
use selixyyap_core::{
    application::{Action, NewThread as Asked},
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, TextInput};
use selixyyap_gpui_session::Session;
use selixyyap_gpui_words::WordBubble;

use super::NewThread;
use crate::common::{
    Check, FieldShape, Host, Sheet, clicked, closing, confirming, field, labeled, preview, problem,
};

const FIRST_LINES: usize = 6;

pub(super) fn fields(
    session: &Entity<Session>,
    cx: &mut Context<'_, Host<NewThread>>,
) -> (Entity<TextInput>, Entity<TextInput>) {
    let asked = session.read(cx).app().state.new_thread().cloned();
    let asked = asked.unwrap_or_default();
    let placeholder = if asked.default_name.is_empty() {
        tr("thread.new_thread").to_owned()
    } else {
        asked.default_name
    };
    let named = |_: &mut NewThread, name| {
        Some(Action::WriteNewThread {
            name: Some(name),
            body: None,
        })
    };
    let written = |_: &mut NewThread, body| {
        Some(Action::WriteNewThread {
            name: None,
            body: Some(body),
        })
    };
    let hint = tr("thread.enter_a_message_to_start_the_conversatio");
    let shape = FieldShape::Lines(FIRST_LINES);
    (
        field((placeholder, FieldShape::Line), &asked.name, named, cx),
        field((hint, shape), &asked.body, written, cx),
    )
}

fn private(asked: &Asked, cx: &Context<'_, Host<NewThread>>) -> Check {
    let words = if asked.private {
        tr("thread.only_people_you_invite_and_moderators_ca_2")
    } else {
        tr("thread.only_people_you_invite_and_moderators_ca")
    };
    let free = !asked.only_private && !asked.starting;
    let next = !asked.private;
    Check::new("thread-private", tr("thread.private_thread"), asked.private)
        .detail(words)
        .on_click(clicked(
            move |_: &mut NewThread| free.then_some(Action::SetThreadPrivate(next)),
            cx,
        ))
}

pub(super) fn form(
    shown: &NewThread,
    asked: &Asked,
    session: &Entity<Session>,
    cx: &Context<'_, Host<NewThread>>,
) -> Sheet {
    let starter = asked
        .message
        .as_ref()
        .and_then(|item| preview(session, item, cx));
    let name = if asked.message.is_some() {
        tr("thread.thread_name_optional")
    } else {
        tr("thread.thread_name")
    };
    let create = if asked.starting {
        tr("thread.creating")
    } else {
        tr("common.create_thread")
    };
    let ready = !asked.starting && !asked.body.is_empty();
    Sheet::new("new-thread")
        .title(tr("thread.new_thread"))
        .children(starter)
        .child(labeled(name, shown.name.clone()))
        .children(asked.can_private.then(|| private(asked, cx)))
        .child(WordBubble::keyed(&shown.words, div(), cx).child(shown.first.clone()))
        .children(asked.error.clone().map(|error| problem(error, cx)))
        .footer(closing(tr("common.cancel"), cx))
        .footer(confirming(create, ButtonKind::Primary, ready, cx))
}
