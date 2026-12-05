use std::sync::Arc;

use gpui::{
    AnyElement, Corners, IntoElement, ObjectFit, ParentElement, Pixels, RenderImage, Styled,
    StyledImage, div, img, px, relative,
};
use selixyyap_chat_core::{hovering, moving};
use selixyyap_gpui_kit::{Theme, color};
use selixyyap_look::initials;

use crate::Avatar;

const DECORATION_RATIO: f32 = 1.2;
const INITIAL_RATIO: f32 = 0.4;

fn picture(avatar: &Avatar, url: &str) -> Option<Arc<RenderImage>> {
    if avatar.moving {
        avatar.ctx.pictures.get_moving(url)
    } else {
        avatar.ctx.pictures.get(url)
    }
}

fn play(
    avatar: &Avatar,
    id: &'static str,
    shown: Arc<RenderImage>,
    (fit, corners): (ObjectFit, Corners<Pixels>),
) -> AnyElement {
    if avatar.ctx.always_moving {
        moving(id, shown, fit, corners).into_any_element()
    } else {
        hovering(id, shown, fit, corners).into_any_element()
    }
}

pub(super) fn face(avatar: &Avatar, colors: Theme) -> AnyElement {
    let size = px(avatar.size);
    let shown = avatar.picture.as_ref().and_then(|url| picture(avatar, url));
    if let Some(shown) = shown {
        if avatar.moving {
            return div()
                .size(size)
                .child(play(
                    avatar,
                    "face",
                    shown,
                    (ObjectFit::Cover, Corners::all(size / 2.)),
                ))
                .into_any_element();
        }
        return img(shown)
            .size(size)
            .rounded_full()
            .object_fit(ObjectFit::Cover)
            .into_any_element();
    }
    div()
        .size(size)
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(color(colors.avatar))
        .text_color(color(colors.text))
        .text_size(px(avatar.size * INITIAL_RATIO))
        .line_height(relative(1.0))
        .child(initials(&avatar.name))
        .into_any_element()
}

pub(super) fn decoration(avatar: &Avatar) -> Option<AnyElement> {
    let shown = picture(avatar, avatar.decoration.as_ref()?)?;
    let side = (avatar.size * DECORATION_RATIO).round();
    let inset = (avatar.size - side) / 2.0;
    let frame = div()
        .absolute()
        .left(px(inset))
        .top(px(inset))
        .size(px(side));
    let drawn = if avatar.moving {
        frame.child(play(
            avatar,
            "decoration",
            shown,
            (ObjectFit::Fill, Corners::default()),
        ))
    } else {
        frame.child(img(shown).size_full())
    };
    Some(drawn.into_any_element())
}
