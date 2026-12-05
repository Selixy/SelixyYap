use gpui::{
    App, Div, FontWeight, ObjectFit, ParentElement, Styled, StyledImage, div, img,
    prelude::FluentBuilder, px,
};
use selixyyap_chat::ChatContext;
use selixyyap_core::chat::{Activity, Profile};
use selixyyap_gpui_kit::{color, metrics, theme};

use super::titled;

const ART: f32 = 60.;

fn art(activity: &Activity, chat: &ChatContext) -> Option<Div> {
    let url = activity.large_image.as_deref()?;
    let picture = chat.pictures.get(url);
    Some(
        div()
            .flex_none()
            .size(px(ART))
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
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .child(
            div()
                .truncate()
                .font_weight(FontWeight::SEMIBOLD)
                .child(activity.name.to_string()),
        )
        .children(more)
}

pub fn activities(profile: &Profile, chat: &ChatContext, cx: &App) -> Vec<Div> {
    profile
        .activities
        .iter()
        .map(|activity| {
            let row = div()
                .flex()
                .items_center()
                .gap(px(metrics::SPACE_SM))
                .children(art(activity, chat))
                .child(lines(activity, cx));
            titled(activity.heading().to_uppercase(), cx).child(row)
        })
        .collect()
}
