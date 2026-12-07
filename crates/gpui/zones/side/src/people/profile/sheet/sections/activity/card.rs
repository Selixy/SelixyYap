use gpui::{
    App, Div, FontWeight, ObjectFit, ParentElement, Styled, StyledImage, div, img,
    prelude::FluentBuilder, px,
};
use selixyyap_chat::ChatContext;
use selixyyap_core::{
    chat::{Activity, Profile},
    i18n::tr,
    selixyyap_discord::activity::Kind,
};
use selixyyap_gpui_kit::{Glyph, Icon, border_wash_color, color, metrics, speaker_color, theme};

use super::elapsed::elapsed_clock;

fn art(activity: &Activity, chat: &ChatContext) -> Option<Div> {
    let url = activity.large_image.as_deref()?;
    let picture = chat.pictures.get(url);
    Some(
        div()
            .flex_none()
            .size(px(metrics::PROFILE_ACTIVITY_ART))
            .when_some(picture, |art, picture| {
                art.child(
                    img(picture)
                        .size_full()
                        .object_fit(ObjectFit::Cover)
                        .rounded(px(metrics::RADIUS_SM)),
                )
            }),
    )
}

fn clock(activity: &Activity, cx: &App) -> Option<Div> {
    let text = elapsed_clock(activity.start?)?;
    Some(
        div()
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_XXS))
            .h(px(metrics::TINY_LINE_HEIGHT))
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .text_color(speaker_color(cx))
            .child(Glyph::new(Icon::Gamepad).size(metrics::TINY_LINE_HEIGHT))
            .child(text),
    )
}

fn lines(activity: &Activity, cx: &App) -> Div {
    let secondary = color(theme(cx).secondary);
    let more = [&activity.details, &activity.state]
        .into_iter()
        .flatten()
        .map(|text| {
            div()
                .truncate()
                .text_color(secondary)
                .child(text.to_string())
        });
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .justify_center()
        .gap(px(metrics::SPACE_XXS))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .child(
            div()
                .truncate()
                .font_weight(FontWeight::SEMIBOLD)
                .child(activity.name.to_string()),
        )
        .children(more)
        .children(clock(activity, cx))
}

pub fn activities(profile: &Profile, chat: &ChatContext, cx: &App) -> Vec<Div> {
    profile
        .activities
        .iter()
        .map(|activity| {
            let heading = match activity.kind {
                Kind::Playing => tr("status.playing").to_owned(),
                _ => activity.heading(),
            };
            let row = div()
                .flex()
                .gap(px(metrics::SPACE_XS))
                .h(px(metrics::PROFILE_ACTIVITY_ART))
                .children(art(activity, chat))
                .child(lines(activity, cx));
            div()
                .flex()
                .flex_col()
                .gap(px(metrics::SPACE_XS))
                .p(px(metrics::SPACE_XS))
                .rounded(px(metrics::RADIUS_SM))
                .bg(border_wash_color(metrics::PROFILE_ACTIVITY_WASH, cx))
                .child(
                    div()
                        .h(px(metrics::SMALL_LINE_HEIGHT))
                        .text_size(px(metrics::SMALL_TEXT_SIZE))
                        .font_weight(FontWeight::MEDIUM)
                        .child(heading),
                )
                .child(row)
        })
        .collect()
}
