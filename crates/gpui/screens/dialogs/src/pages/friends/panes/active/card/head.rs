// L'en-tête d'une carte : l'avatar de l'ami, son pseudo, le jeu et le temps écoulé, l'icône.

use gpui::{App, Div, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_chat::{
    ChatContext,
    people::{Avatar, Status},
};
use selixyyap_core::{
    application::AppState,
    chat::Friend,
    i18n::{self, tr},
    selixyyap_discord::activity::{Activity, Kind},
};
use selixyyap_gpui_kit::{card_head_ground, color, metrics, theme};

use super::art::art;
use crate::pages::friends::{lists::label, panes::active::time::elapsed};

pub(super) fn head(
    friend: &Friend,
    activity: &Activity,
    (state, chat): (&AppState, &ChatContext),
    cx: &App,
) -> Div {
    let id = SharedString::from(format!("active-{}", friend.id));
    let avatar = Avatar::new(id.clone(), friend.name.clone(), chat.clone())
        .size(metrics::ACTIVE_AVATAR)
        .ground(color(card_head_ground(cx)))
        .picture(friend.avatar.as_deref())
        .status(friend.presence.map(Status::from));
    let line = match (activity.kind, activity.start.and_then(elapsed)) {
        (Kind::Listening, _) => i18n::fill(tr("active_now.listening_to"), &[&activity.name]),
        (_, Some(since)) => format!("{} - {since}", activity.name),
        _ => activity.name.to_string(),
    };
    div()
        .flex()
        .items_start()
        .gap(px(metrics::SPACE_SM))
        .h(px(metrics::ACTIVE_HEAD_HEIGHT))
        .child(
            div()
                .flex_none()
                .mt(px(metrics::ACTIVE_HEAD_AVATAR_TOP))
                .child(avatar),
        )
        .child(texts(label(&id, friend, (chat, state.cosmetics)), line, cx))
        .children((activity.kind != Kind::Listening).then(|| {
            div()
                .mt(px(metrics::ACTIVE_HEAD_ICON_TOP))
                .child(art(
                    activity,
                    (metrics::ACTIVE_ICON, metrics::RADIUS_XS),
                    chat,
                ))
        }))
}

fn texts(name: impl IntoElement, line: String, cx: &App) -> Div {
    let colors = theme(cx);
    div()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .truncate()
                .line_height(px(metrics::ICON_MEDIUM))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color(colors.text))
                .child(name),
        )
        .child(
            div()
                .truncate()
                .relative()
                .top(px(metrics::ACTIVE_SMALL_TEXT_DROP))
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .line_height(px(metrics::SMALL_LINE_HEIGHT))
                .text_color(color(colors.muted))
                .child(line),
        )
}
