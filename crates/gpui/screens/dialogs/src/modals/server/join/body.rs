use gpui::Styled;
use gpui::{Context, Div, Entity, ParentElement};
use selixyyap_chat::Surface;
use selixyyap_core::{
    application::{Action, JoinDialog},
    chat::InvitePreview,
    i18n::tr,
};
use selixyyap_dialogs::{Face, invite_detail, join_words};
use selixyyap_gpui_kit::{Button, ButtonKind, ModalSize};
use selixyyap_gpui_session::Session;

use super::Join;
use crate::common::{
    Host, Sheet, card, chips, closing, confirming, note, problem, required, sending, stack,
};

const EXAMPLES: [&str; 3] = [
    "hTKzmak",
    "https://discord.gg/hTKzmak",
    "https://discord.gg/wumpus-friends",
];

fn found(preview: &InvitePreview, session: &Entity<Session>, cx: &Context<'_, Host<Join>>) -> Div {
    let chat = Session::chat(session, Surface::Preview, cx);
    let face = Face::Server(preview.icon.clone());
    card(
        Some(&face),
        &preview.name,
        [invite_detail(preview)],
        &chat,
        cx,
    )
}

fn confirm(join: &JoinDialog, label: &'static str, cx: &Context<'_, Host<Join>>) -> Button {
    let busy = join.resolving || join.joining;
    let action: fn() -> Action = if join.form.is_some() {
        || Action::OpenJoinForm
    } else if join.preview.is_some() {
        || Action::JoinServer
    } else {
        return confirming(label, ButtonKind::Primary, !busy, cx);
    };
    sending("join-confirm", label, action, cx)
        .kind(ButtonKind::Primary)
        .disabled(busy)
}

pub(super) fn body(
    shown: &Join,
    join: &JoinDialog,
    session: &Entity<Session>,
    cx: &Context<'_, Host<Join>>,
) -> Sheet {
    let words = join_words(join);
    let mut modal = Sheet::new("join")
        .size(ModalSize::Small)
        .centered()
        .title(words.title);
    if !join.from_link {
        let looks = stack()
            .child(note(tr("server_dialogs.invites_should_look_like"), cx))
            .child(chips(EXAMPLES, cx));
        modal = modal
            .subtitle(tr(
                "server_dialogs.paste_an_invite_link_or_code_to_join_a_s",
            ))
            .child(required(
                tr("server_dialogs.invite_link"),
                shown.input.clone(),
                cx,
            ))
            .child(looks);
    }
    let captcha = join.captcha.is_some().then(|| {
        sending(
            "join-captcha",
            tr("server_dialogs.open_the_captcha_again"),
            || Action::OpenJoinCaptcha,
            cx,
        )
    });
    let modal = modal
        .children(
            join.preview
                .as_ref()
                .map(|preview| found(preview, session, cx)),
        )
        .children((!words.status.is_empty()).then(|| note(words.status, cx)))
        .children(join.error.clone().map(|error| problem(error, cx)))
        .footer(closing(words.close, cx).flex_none());
    let modal = match captcha {
        Some(captcha) => modal.footer(captcha.flex_none()),
        None => modal,
    };
    let modal = if join.from_link {
        modal
    } else {
        modal.footer(
            sending(
                "join-create-server",
                tr("server_dialogs.create_a_server"),
                || Action::OpenCreateServer,
                cx,
            )
            .flex_none(),
        )
    };
    match words.confirm {
        Some(label) => modal.footer(confirm(join, label, cx).flex_none()),
        None => modal,
    }
}
