use gpui::{
    App, Corners, Div, Hsla, IntoElement, ObjectFit, ParentElement, Styled, div,
    prelude::FluentBuilder, px,
};
use selixyyap_chat::{
    hovering, moving,
    people::{Avatar, Status},
};
use selixyyap_core::chat::Profile;
use selixyyap_gpui_kit::{color, metrics, rgb_color, theme};

use super::identity::custom_status;
use crate::people::profile::SheetLook;

const BANNER: f32 = metrics::PROFILE_BANNER_HEIGHT;
const FACE: f32 = metrics::PROFILE_FACE_SIZE;
const HEADER: f32 = 144.;

fn banner(profile: &Profile, look: &SheetLook, cx: &App) -> Div {
    let ground = profile
        .accent
        .map_or_else(|| color(theme(cx).sunken), rgb_color);
    let picture = profile
        .banner
        .as_deref()
        .and_then(|url| {
            if look.cosmetics.moving {
                look.chat.pictures.get_moving(url)
            } else {
                look.chat.pictures.get(url)
            }
        });
    let radius = px(metrics::RADIUS_SM);
    div()
        .relative()
        .flex_none()
        .overflow_hidden()
        .h(px(BANNER))
        .rounded_t(px(metrics::RADIUS_SM))
        .bg(ground)
        .when_some(picture, |banner, picture| {
            let corners = Corners {
                top_left: radius,
                top_right: radius,
                bottom_left: px(0.),
                bottom_right: px(0.),
            };
            let layer = match look.chat.always_moving {
                true => moving("banner", picture, ObjectFit::Cover, corners).into_any_element(),
                false => hovering("banner", picture, ObjectFit::Cover, corners).into_any_element(),
            };
            banner.child(div().absolute().inset_0().child(layer))
        })
}

fn face(profile: &Profile, look: &SheetLook, ground: Hsla) -> Div {
    let avatar = Avatar::new("profile-face", profile.name.clone(), look.chat.clone())
        .size(FACE)
        .picture(profile.avatar.as_deref())
        .decoration(look.cosmetics.decoration(profile.decoration.as_deref()))
        .status(profile.presence.map(Status::from))
        .ground(ground)
        .moving(look.cosmetics.moving);
    div()
        .absolute()
        .top(px(BANNER - metrics::PROFILE_FACE_OVERLAP))
        .left(px(metrics::PROFILE_FACE_LEFT))
        .child(avatar)
}

fn status_bubble(profile: &Profile, look: &SheetLook, cx: &App) -> Option<Div> {
    let theme = theme(cx);
    let words = custom_status(profile, look)?;
    Some(
        div()
            .absolute()
            .top(px(metrics::PROFILE_STATUS_TOP))
            .left(px(metrics::PROFILE_STATUS_LEFT))
            .right(px(metrics::PROFILE_STATUS_RIGHT))
            .flex()
            .child(
                div()
                    .max_w_full()
                    .px(px(metrics::SPACE_SM))
                    .py(px(metrics::SPACE_XS))
                    .rounded(px(metrics::RADIUS_LG))
                    .border_1()
                    .border_color(color(theme.line))
                    .bg(color(theme.raised))
                    .text_color(color(theme.text))
                    .child(words),
            ),
    )
}

pub fn top(profile: &Profile, look: &SheetLook, cx: &App) -> Div {
    div()
        .relative()
        .flex()
        .flex_col()
        .flex_none()
        .h(px(HEADER))
        .child(banner(profile, look, cx))
        .child(face(profile, look, look.ground))
        .children(status_bubble(profile, look, cx))
}
