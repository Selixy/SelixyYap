use gpui::{
    App, Corners, Div, Hsla, IntoElement, ObjectFit, ParentElement, Styled, div,
    prelude::FluentBuilder, px,
};
use selixyyap_chat::people::Avatar;
use selixyyap_core::chat::Profile;
use selixyyap_gpui_kit::{Motion, animated, color, metrics, rgb_color, theme};

use super::{
    bubble::status_bubble,
    measure::{header_height, shown_status},
    shape::HeaderShape,
};
use crate::people::profile::SheetLook;

fn banner(profile: &Profile, look: &SheetLook, height: f32, cx: &App) -> Div {
    let ground = profile
        .accent
        .map_or_else(|| color(theme(cx).sunken), rgb_color);
    let picture = profile
        .banner
        .as_deref()
        .and_then(|url| look.chat.pictures.get_moving(url));
    let radius = px(metrics::RADIUS_SM);
    div()
        .relative()
        .flex_none()
        .overflow_hidden()
        .h(px(height))
        .rounded_t(px(metrics::RADIUS_SM))
        .bg(ground)
        .when_some(picture, |banner, picture| {
            let corners = Corners {
                top_left: radius,
                top_right: radius,
                bottom_left: px(0.),
                bottom_right: px(0.),
            };
            let layer = animated("banner", Motion::Media, picture, ObjectFit::Cover, corners);
            banner.child(div().absolute().inset_0().child(layer))
        })
}

fn face(profile: &Profile, look: &SheetLook, shape: HeaderShape, ground: Hsla) -> Div {
    let avatar = Avatar::new("profile-face", profile.name.clone(), look.chat.clone())
        .size(shape.face)
        .picture(profile.avatar.as_deref())
        .decoration(look.cosmetics.decoration(profile.decoration.as_deref()))
        .status(Some(shown_status(profile.presence)))
        .ground(ground)
        .moving(look.cosmetics.moving)
        .in_card();
    div()
        .absolute()
        .top(px(shape.face_top))
        .left(px(shape.face_left))
        .child(avatar)
}

pub fn top(profile: &Profile, look: &SheetLook, shape: HeaderShape, cx: &App) -> Div {
    let bubble = status_bubble(profile, shape.status_left, cx);
    let height = header_height(bubble.is_some(), shape);
    div()
        .relative()
        .flex()
        .flex_col()
        .flex_none()
        .h(px(height))
        .child(banner(profile, look, shape.banner, cx))
        .child(face(profile, look, shape, look.ground))
        .children(bubble)
}
