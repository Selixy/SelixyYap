use std::sync::Arc;

use gpui::{App, Context, Entity, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat::{
    Surface,
    text::{Look, RichText, markdown_body},
};
use selixyyap_core::{
    application::{Action, NewPost as Post},
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, Scroller, TextInput};
use selixyyap_gpui_session::Session;
use selixyyap_gpui_words::WordBubble;

use super::{NewPost, attach::attachments, tags::tags};
use crate::common::{FieldShape, Host, Sheet, closing, confirming, field, labeled, problem};

const BODY_LINES: usize = 6;
const GUIDELINES_MOST: f32 = 160.0;

pub(super) fn fields(
    session: &Entity<Session>,
    cx: &mut Context<'_, Host<NewPost>>,
) -> (Entity<TextInput>, Entity<TextInput>) {
    let post = session.read(cx).app().state.new_post().cloned();
    let post = post.unwrap_or_default();
    let titled = |_: &mut NewPost, title| {
        Some(Action::WriteNewPost {
            title: Some(title),
            body: None,
        })
    };
    let written = |_: &mut NewPost, body| {
        Some(Action::WriteNewPost {
            title: None,
            body: Some(body),
        })
    };
    let hint = (tr("forum.enter_a_message"), FieldShape::Lines(BODY_LINES));
    (
        field(
            (tr("forum.title"), FieldShape::Line),
            &post.title,
            titled,
            cx,
        ),
        field(hint, &post.body, written, cx),
    )
}

fn guidelines(session: &Entity<Session>, cx: &App) -> Option<impl IntoElement + use<>> {
    let topic = session.read(cx).state().topic.as_ref()?;
    if topic.body.trim().is_empty() {
        return None;
    }
    let body = Arc::new(markdown_body(&topic.body, &[]));
    let chat = Session::chat(session, Surface::Preview, cx);
    let text = RichText::new("post-guidelines", body, chat, Look::message(cx));
    let shown = Scroller::new("post-guidelines-scroll")
        .max_h(px(GUIDELINES_MOST))
        .child(text);
    Some(shown)
}

pub(super) fn form(
    shown: &NewPost,
    post: &Post,
    session: &Entity<Session>,
    cx: &Context<'_, Host<NewPost>>,
) -> Sheet {
    let label = if post.posting {
        tr("common.posting")
    } else {
        tr("common.post")
    };
    let state = session.read(cx).state();
    Sheet::new("new-post")
        .title(tr("forum.new_post"))
        .child(labeled(tr("forum.post_title"), shown.title.clone()))
        .children(tags(post, session, cx))
        .children(guidelines(session, cx))
        .child(WordBubble::keyed(&shown.words, div(), cx).child(shown.body.clone()))
        .child(attachments(post, state, cx))
        .children(post.error.clone().map(|error| problem(error, cx)))
        .footer(closing(tr("common.cancel"), cx))
        .footer(confirming(label, ButtonKind::Primary, !post.posting, cx))
}
