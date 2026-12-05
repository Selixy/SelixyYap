use gpui::{
    Context, Div, ElementId, Entity, FontWeight, IntoElement, ParentElement, SharedString, Styled,
    div, px,
};
use selixyyap_chat::{Surface, people::Avatar};
use selixyyap_core::{
    application::{Action, InviteDialog},
    i18n::tr,
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Scroller, color, metrics, theme};
use selixyyap_gpui_session::Session;

use super::Invite;
use crate::common::{Host, clicked};

const FACE: f32 = 32.0;
const LIST_HEIGHT: f32 = 296.0;
const MOST_ROWS: usize = 50;
const ROW_HEIGHT: f32 = 48.0;

pub(super) fn friends(
    shown: &Invite,
    invite: &InviteDialog,
    session: &Entity<Session>,
    cx: &Context<'_, Host<Invite>>,
) -> Scroller {
    let state = session.read(cx).state();
    let chat = Session::chat(session, Surface::Preview, cx);
    let server = state
        .servers
        .iter()
        .find(|server| server.channels.contains(&invite.room))
        .map(|server| server.id.clone())
        .unwrap_or_default();
    let wanted = shown.search.read(cx).text().to_lowercase();
    let secondary = color(theme(cx).secondary);
    let rows = state
        .friends
        .iter()
        .filter(|friend| friend.name.to_lowercase().contains(&wanted))
        .take(MOST_ROWS)
        .enumerate()
        .map(|(index, friend)| {
            let picture = Avatar::new(
                ElementId::from(("invite-face", index)),
                friend.name.clone(),
                chat.clone(),
            )
            .size(FACE)
            .picture(friend.avatar.as_deref());
            let nickname = friend
                .nickname
                .as_deref()
                .filter(|name| *name != friend.name);
            let texts = texts(&friend.name, nickname, secondary);
            let (user, server) = (friend.id.clone(), server.clone());
            let sent = shown.sent.contains(&friend.id);
            let label = if sent {
                tr("server_dialogs.invite_sent")
            } else {
                tr("server_dialogs.invite_friend")
            };
            let invite = Button::new(ElementId::from(("invite-friend", index)), label)
                .kind(ButtonKind::Secondary)
                .size(ButtonSize::Sm)
                .disabled(sent)
                .on_click(clicked(
                    move |shown: &mut Invite| {
                        shown.sent.push(user.clone());
                        Some(Action::InviteToServer {
                            user: user.clone(),
                            server: server.clone(),
                        })
                    },
                    cx,
                ));
            row(picture, texts, invite)
        });
    Scroller::new("invite-friends")
        .h(px(LIST_HEIGHT))
        .children(rows)
}

fn texts(name: &str, nickname: Option<&str>, secondary: gpui::Hsla) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .truncate()
                .font_weight(FontWeight::SEMIBOLD)
                .child(SharedString::from(name.to_owned())),
        )
        .children(nickname.map(|nickname| {
            div()
                .truncate()
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .text_color(secondary)
                .child(SharedString::from(nickname.to_owned()))
        }))
}

fn row(picture: impl IntoElement, texts: Div, invite: Button) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_SM))
        .h(px(ROW_HEIGHT))
        .child(picture)
        .child(texts)
        .child(invite)
}
