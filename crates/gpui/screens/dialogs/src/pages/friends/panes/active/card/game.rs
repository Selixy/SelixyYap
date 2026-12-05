// La section d'une carte : un jeu (icône, nom, joueurs) ou un morceau (pochette, titre, artiste).

use gpui::{
    App, Div, FontWeight, ObjectFit, ParentElement, SharedString, Styled, StyledImage, div, img,
    px,
};
use selixyyap_chat::{ChatContext, people::Avatar};
use selixyyap_core::{
    application::AppState,
    chat::Friend,
    i18n::{self, tr},
    selixyyap_discord::activity::{Activity, Kind},
};
use selixyyap_gpui_kit::{color, metrics, theme};

use super::art::{art, players};

fn lines(friend: &Friend, activity: &Activity, state: &AppState) -> (String, String) {
    if activity.kind == Kind::Listening {
        let title = activity.details.as_deref().unwrap_or(&activity.name);
        return (title.to_owned(), activity.state.as_deref().unwrap_or("").to_owned());
    }
    let count = players(friend, state);
    let people = if count == 1 {
        tr("active_now.one_person").to_owned()
    } else {
        i18n::fill(tr("active_now.people"), &[&count])
    };
    (activity.name.to_string(), people)
}

fn cover(activity: &Activity, chat: &ChatContext) -> Div {
    let radius = if activity.kind == Kind::Listening {
        metrics::RADIUS_XS
    } else {
        0.0
    };
    let small = activity
        .small_image
        .as_deref()
        .filter(|_| activity.kind == Kind::Listening)
        .and_then(|url| chat.pictures.get(url));
    div()
        .relative()
        .flex_none()
        .mb(px(metrics::ACTIVE_GAME_ICON_GAP))
        .child(art(activity, (metrics::ACTIVE_GAME_ICON, radius), chat))
        .children(small.map(|picture| {
            div()
                .absolute()
                .right(px(-metrics::ACTIVE_COVER_BADGE_OVERHANG))
                .bottom(px(-metrics::ACTIVE_COVER_BADGE_OVERHANG))
                .size(px(metrics::ACTIVE_COVER_BADGE))
                .rounded_full()
                .overflow_hidden()
                .child(img(picture).size_full().object_fit(ObjectFit::Cover))
        }))
}

pub(super) fn game(
    friend: &Friend,
    activity: &Activity,
    (state, chat): (&AppState, &ChatContext),
    cx: &App,
) -> Div {
    let colors = theme(cx);
    let (title, subline) = lines(friend, activity, state);
    let party = (activity.kind != Kind::Listening).then(|| {
        Avatar::new(
            SharedString::from(format!("active-party-{}", friend.id)),
            friend.name.clone(),
            chat.clone(),
        )
        .size(metrics::ACTIVE_ICON)
        .picture(friend.avatar.as_deref())
    });
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_SM))
        .h(px(metrics::ACTIVE_GAME_HEIGHT))
        .child(cover(activity, chat))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .truncate()
                        .relative()
                        .top(px(metrics::ACTIVE_SMALL_TEXT_DROP))
                        .text_size(px(metrics::SMALL_TEXT_SIZE))
                        .line_height(px(metrics::SMALL_LINE_HEIGHT))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(color(colors.text))
                        .child(title),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(metrics::TIME_TEXT_SIZE))
                        .line_height(px(metrics::TINY_LINE_HEIGHT))
                        .text_color(color(colors.muted))
                        .child(subline),
                ),
        )
        .children(party)
}
