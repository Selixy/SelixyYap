use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};

use super::{
    avatars::stack,
    parts::{avatar, body, button_face, header, link_body},
    reactions::reactions,
};
use crate::{color, metrics, plain_theme, theme};

const BOX_HEIGHT: f32 = 200.0;
const SECOND_TOP: f32 = 127.0;
const SECOND_AVATAR_TOP: f32 = 131.0;
const SECOND_TEXT_TOP: f32 = 151.0;
const HEADER_TOP: f32 = 25.0;
const AVATAR_TOP: f32 = 29.0;
const TEXT_TOP: f32 = 49.0;
const REACTIONS_TOP: f32 = 75.0;
const BUTTON_TOP: f32 = 153.0;

#[derive(IntoElement)]
pub struct ChatPreview {
    pub names: [AnyElement; 2],
    pub faces: [AnyElement; 2],
    pub stack: [AnyElement; 3],
    pub time: SharedString,
    pub first: SharedString,
    pub second: SharedString,
    pub link: SharedString,
    pub button: SharedString,
    pub emoji: [SharedString; 2],
    pub counts: [SharedString; 2],
}

impl RenderOnce for ChatPreview {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let muted = color(theme.muted);
        let ChatPreview {
            names: [first_name, second_name],
            faces: [first_face, second_face],
            stack: faces,
            time,
            first,
            second,
            link,
            button,
            emoji,
            counts,
        } = self;
        div()
            .relative()
            .w_full()
            .h(px(BOX_HEIGHT))
            .rounded(px(metrics::RADIUS_SM))
            .border_1()
            .border_color(muted.opacity(metrics::PREVIEW_EDGE_ALPHA))
            .bg(color(plain_theme(cx).panel))
            .child(header(first_name, &time, HEADER_TOP, muted))
            .child(avatar(first_face, AVATAR_TOP))
            .child(body(&first, TEXT_TOP, color(theme.text)))
            .child(reactions(emoji, counts, REACTIONS_TOP, &theme))
            .child(header(second_name, &time, SECOND_TOP, muted))
            .child(avatar(second_face, SECOND_AVATAR_TOP))
            .child(link_body(
                &second,
                &link,
                SECOND_TEXT_TOP,
                (color(theme.text), color(theme.link)),
            ))
            .child(button_face(
                &button,
                BUTTON_TOP,
                color(theme.accent),
                color(theme.on_accent),
            ))
            .child(stack(faces))
    }
}
