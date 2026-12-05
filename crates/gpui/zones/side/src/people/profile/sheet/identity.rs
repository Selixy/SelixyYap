use gpui::{App, Div, FontWeight, ImageSource, ParentElement, Styled, div, img, px};
use selixyyap_chat::{
    ChatContext,
    people::{Name, rich},
};
use selixyyap_core::{chat::Profile, selixyyap_discord::activity};
use selixyyap_gpui_kit::{color, metrics, theme};

use crate::people::profile::SheetLook;

const BADGES_SHOWN: usize = 6;

pub fn server_tag(profile: &Profile, chat: &ChatContext, cx: &App) -> Option<Div> {
    let tag = profile.tag.as_ref()?;
    let theme = theme(cx);
    let badge = tag
        .badge
        .as_ref()
        .and_then(|url| chat.pictures.get(url))
        .map(|picture| img(ImageSource::Render(picture)).size(px(metrics::PROFILE_TAG_BADGE)));
    Some(
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(metrics::SPACE_XXS / 2.))
            .h(px(metrics::BUTTON_XS))
            .px(px(metrics::PROFILE_TAG_PADDING))
            .rounded(px(metrics::PROFILE_BADGE_RADIUS))
            .bg(color(theme.button_default))
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .line_height(px(metrics::TINY_LINE_HEIGHT))
            .text_color(color(theme.text))
            .children(badge)
            .child(tag.text.to_string()),
    )
}

pub fn badges(profile: &Profile, chat: &ChatContext, cx: &App) -> Option<Div> {
    if profile.badges.is_empty() {
        return None;
    }
    let more = profile.badges.len().saturating_sub(BADGES_SHOWN);
    let icons = profile
        .badges
        .iter()
        .take(BADGES_SHOWN)
        .filter_map(|badge| chat.pictures.get(&badge.icon))
        .map(|picture| img(ImageSource::Render(picture)).size(px(metrics::PROFILE_BADGE_SIZE)));
    let counter = (more > 0).then(|| div().child(format!("+{more}")));
    Some(
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(metrics::SPACE_XXS / 2.))
            .px(px(metrics::PROFILE_BADGES_PADDING))
            .h(px(metrics::PROFILE_BADGES_HEIGHT))
            .rounded(px(metrics::PROFILE_BADGE_RADIUS))
            .bg(color(theme(cx).button_default))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .children(icons)
            .children(counter),
    )
}

fn handle_line(profile: &Profile, chat: &ChatContext, cx: &App) -> Option<Div> {
    let parts: Vec<&str> = [profile.handle.as_str(), profile.pronouns.as_str()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect();
    (!parts.is_empty()).then(|| {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(metrics::PROFILE_HANDLE_GAP))
            .min_h(px(metrics::BUTTON_XS))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .line_height(px(metrics::SMALL_LINE_HEIGHT))
            .text_color(color(theme(cx).text))
            .child(parts.join(" \u{2022} "))
            .children(server_tag(profile, chat, cx))
            .children(badges(profile, chat, cx))
    })
}

pub fn custom_status(profile: &Profile, look: &SheetLook) -> Option<Div> {
    let line = profile.activity.as_deref()?;
    if activity::subline(&profile.activities, Some(line))
        .name
        .is_some()
    {
        return None;
    }
    Some(
        div()
            .flex()
            .items_start()
            .gap(px(metrics::SPACE_XXS))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .line_height(px(metrics::SMALL_LINE_HEIGHT))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .child(rich(&look.chat, line.to_owned())),
            ),
    )
}

pub fn identity(profile: &Profile, look: &SheetLook, cx: &App) -> Div {
    let shown = look.nickname.as_deref().unwrap_or(&profile.name);
    let name = Name::new("profile-name", shown.to_owned(), look.chat.clone())
        .color(profile.color)
        .style(look.cosmetics.style(profile.style.as_deref()).copied())
        .effect(true)
        .looped(true)
        .size(metrics::TITLE_TEXT_SIZE)
        .weight(FontWeight::BOLD);
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .items_center()
                .h(px(metrics::BUTTON_XS))
                .child(name),
        )
        .children(handle_line(profile, &look.chat, cx))
}
