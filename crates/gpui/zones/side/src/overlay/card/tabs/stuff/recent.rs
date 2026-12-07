use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{
    App, Div, FontWeight, ImageSource, IntoElement, ObjectFit, ParentElement, Styled, StyledImage,
    div, img, px,
};
use selixyyap_chat::ChatContext;
use selixyyap_core::{application::ProfileView, chat::RecentActivity, i18n::tr};
use selixyyap_gpui_kit::{Glyph, Icon, Scroller, border_wash_color, color, metrics, theme};

use super::{empty::empty, since::since};

fn art(entry: &RecentActivity, chat: &ChatContext) -> Option<Div> {
    let url = entry.picture.as_deref()?;
    let picture = chat.pictures.get(url).map(|picture| {
        img(ImageSource::Render(picture))
            .size_full()
            .rounded(px(metrics::RADIUS_SM))
            .object_fit(ObjectFit::Cover)
    });
    Some(
        div()
            .flex_none()
            .size(px(metrics::PROFILE_ACTIVITY_ART))
            .children(picture),
    )
}

fn detail(entry: &RecentActivity, now: u64, cx: &App) -> Div {
    let game = !entry.music && entry.picture.is_some();
    let words = [
        Some(entry.subtitle.clone()).filter(|words| !words.is_empty()),
        entry.at.map(|at| since(at, now)),
    ];
    let ink = color(theme(cx).secondary);
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .h(px(metrics::TINY_LINE_HEIGHT))
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .text_color(ink)
        .children(game.then(|| {
            Glyph::new(Icon::Gamepad)
                .size(metrics::PROFILE_RECENT_ICON)
                .color(ink)
        }))
        .children(words.into_iter().flatten())
}

fn card(entry: &RecentActivity, now: u64, chat: &ChatContext, cx: &App) -> Div {
    let name = div()
        .truncate()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .child(entry.title.clone());
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(metrics::PROFILE_RECENT_CARD))
        .p(px(metrics::SPACE_SM))
        .gap(px(metrics::SPACE_SM))
        .rounded(px(metrics::RADIUS_MD))
        .bg(border_wash_color(metrics::PROFILE_ACTIVITY_WASH, cx))
        .children(art(entry, chat))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap(px(metrics::SPACE_XXS))
                .child(name)
                .child(detail(entry, now, cx)),
        )
}

pub fn activity(view: &ProfileView, chat: &ChatContext, cx: &App) -> impl IntoElement {
    let recent = &view.profile.recent;
    if recent.is_empty() {
        return empty(tr("profile.full.nothing_going_on_right_now"), cx).into_any_element();
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as u64);
    let heading = div()
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .line_height(px(metrics::TINY_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .child(tr("profile.full.recent_activity"));
    Scroller::new("person-activity")
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(metrics::SPACE_XS))
                .child(heading)
                .children(recent.iter().map(|entry| card(entry, now, chat, cx))),
        )
        .into_any_element()
}
