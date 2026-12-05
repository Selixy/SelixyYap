use gpui::{
    AnyElement, App, Div, FontWeight, IntoElement, ParentElement, Styled, div,
    prelude::FluentBuilder, px,
};
use selixyyap_chat::{
    ChatContext,
    people::{Avatar, Name},
};
use selixyyap_core::{application::ProfileView, chat::Profile, i18n::tr};
use selixyyap_gpui_kit::{color, metrics, theme};

use crate::people::profile::{SheetLook, badges, server_tag};

const FACES: usize = 3;
const FACE: f32 = 16.;
const PRONOUNS_WIDTH: f32 = 100.;

fn handle(
    profile: &Profile,
    chat: &ChatContext,
    pronouns: Option<AnyElement>,
    cx: &App,
) -> Div {
    let spoken = if pronouns.is_some() { "" } else { profile.pronouns.as_str() };
    let words = [profile.handle.as_str(), spoken]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" \u{2022} ");
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .min_h(px(metrics::BUTTON_XS))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .text_color(color(theme(cx).text))
        .child(words)
        .children(pronouns.map(|input| div().min_w(px(PRONOUNS_WIDTH)).child(input)))
        .children(server_tag(profile, chat, cx))
        .children(badges(profile, chat, cx))
}

fn mutual(count: usize, one: &str, many: &str, cx: &App) -> Div {
    let words = if count == 1 { one } else { many };
    div()
        .flex()
        .items_center()
        .h(px(metrics::BUTTON_XS))
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .text_color(color(theme(cx).secondary))
        .child(words.replace("{}", &count.to_string()))
}

fn friends(profile: &Profile, chat: &ChatContext, own: bool, cx: &App) -> Option<Div> {
    if own || profile.friends.is_empty() {
        return None;
    }
    let faces = profile
        .friends
        .iter()
        .take(FACES)
        .enumerate()
        .map(|(index, friend)| {
            let face = Avatar::new(("mutual", index), friend.name.clone(), chat.clone())
                .size(FACE)
                .picture(friend.avatar.as_deref());
            div()
                .when(index > 0, |face| face.ml(px(-metrics::SPACE_XXS)))
                .child(face)
        });
    Some(
        div()
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_XS))
            .child(div().flex().children(faces))
            .child(mutual(
                profile.friends.len(),
                tr("profile.face.mutual_friend"),
                tr("profile.face.mutual_friends"),
                cx,
            )),
    )
}

pub fn identity(
    view: &ProfileView,
    look: &SheetLook,
    own: bool,
    (typed_name, pronouns): (Option<AnyElement>, Option<AnyElement>),
    cx: &App,
) -> Div {
    let profile = &view.profile;
    let name = typed_name.unwrap_or_else(|| {
        Name::new("profile-name", profile.name.clone(), look.chat.clone())
            .color(profile.color)
            .style(look.cosmetics.style(profile.style.as_deref()).copied())
            .effect(true)
            .hovered(true)
            .looped(true)
            .size(metrics::TITLE_TEXT_SIZE)
            .weight(FontWeight::SEMIBOLD)
            .into_any_element()
    });
    let servers = (!own && !profile.servers.is_empty()).then(|| {
        mutual(
            profile.servers.len(),
            tr("profile.face.mutual_server"),
            tr("profile.face.mutual_servers"),
            cx,
        )
    });
    div()
        .flex()
        .flex_col()
        .child(div().min_h(px(metrics::TITLE_LINE_HEIGHT)).child(name))
        .child(handle(profile, &look.chat, pronouns, cx))
        .children(friends(profile, &look.chat, own, cx))
        .children(servers)
}
