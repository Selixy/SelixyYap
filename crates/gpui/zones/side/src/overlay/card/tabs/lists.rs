use gpui::{App, Div, ParentElement, Styled, div, px};
use selixyyap_chat::{ChatContext, people::Avatar};
use selixyyap_core::{chat::Profile, i18n::tr};
use selixyyap_gpui_kit::{color, metrics, theme};

const FACE: f32 = 40.;

fn row(face: impl gpui::IntoElement, name: String, cx: &App) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_SM))
        .p(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_SM))
        .bg(color(theme(cx).raised))
        .child(face)
        .child(div().min_w_0().truncate().child(name))
}

fn empty(words: &str, cx: &App) -> Div {
    div()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .text_color(color(theme(cx).secondary))
        .child(words.to_owned())
}

pub fn friends(profile: &Profile, chat: &ChatContext, cx: &App) -> Div {
    if profile.friends.is_empty() {
        return empty(tr("profile.look.no_mutual_friends"), cx);
    }
    let rows = profile.friends.iter().enumerate().map(|(index, friend)| {
        let face = Avatar::new(("friend", index), friend.name.clone(), chat.clone())
            .size(FACE)
            .picture(friend.avatar.as_deref());
        row(face, friend.name.clone(), cx)
    });
    div()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_XS))
        .children(rows)
}

pub fn servers(profile: &Profile, chat: &ChatContext, cx: &App) -> Div {
    if profile.servers.is_empty() {
        return empty(tr("profile.look.no_mutual_servers"), cx);
    }
    let rows = profile.servers.iter().enumerate().map(|(index, server)| {
        let face = Avatar::new(("server", index), server.name.clone(), chat.clone())
            .size(FACE)
            .picture(server.icon.as_deref());
        row(face, server.name.clone(), cx)
    });
    div()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_XS))
        .children(rows)
}
