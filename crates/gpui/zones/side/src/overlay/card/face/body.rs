use gpui::{
    AnyElement, App, Div, FontWeight, IntoElement, ParentElement, Styled, div, px,
};
use selixyyap_chat::{
    ChatContext,
    people::Name,
};
use selixyyap_core::{application::ProfileView, chat::Profile};
use selixyyap_gpui_kit::{color, metrics, theme};

use crate::people::profile::{SheetLook, badges, mutuals, server_tag};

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

pub fn identity(
    view: &ProfileView,
    look: &SheetLook,
    own: bool,
    (typed_name, pronouns): (Option<AnyElement>, Option<AnyElement>),
    cx: &App,
) -> Div {
    let profile = &view.profile;
    let (size, line) = if view.large {
        (metrics::DISPLAY_TEXT_SIZE, metrics::DISPLAY_LINE_HEIGHT)
    } else {
        (metrics::TITLE_TEXT_SIZE, metrics::TITLE_LINE_HEIGHT)
    };
    let name = typed_name.unwrap_or_else(|| {
        Name::new("profile-name", profile.name.clone(), look.chat.clone())
            .color(profile.color)
            .style(look.cosmetics.style(profile.style.as_deref()).copied())
            .effect(true)
            .hovered(true)
            .looped(true)
            .size(size)
            .weight(FontWeight::SEMIBOLD)
            .into_any_element()
    });
    let shared = (!own)
        .then(|| mutuals(profile, look, cx))
        .flatten()
        .map(|shared| shared.mt(px(metrics::SPACE_XS)));
    div()
        .flex()
        .flex_col()
        .child(div().min_h(px(line)).child(name))
        .child(handle(profile, &look.chat, pronouns, cx))
        .children(shared)
}
