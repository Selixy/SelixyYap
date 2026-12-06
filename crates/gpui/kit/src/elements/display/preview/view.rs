use gpui::{App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px};

use super::{
    avatars::stack,
    parts::{avatar, body, button_face, header, link_body},
    reactions::reactions,
};
use crate::{color, metrics, theme};

const BOX_HEIGHT: f32 = 178.0;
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
    pub name: SharedString,
    pub time: SharedString,
    pub first: SharedString,
    pub second: SharedString,
    pub link: SharedString,
    pub button: SharedString,
    pub counts: [SharedString; 2],
}

impl RenderOnce for ChatPreview {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let accent = color(theme.accent);
        let muted = color(theme.muted);
        let text = color(theme.text);
        let raised = color(theme.raised);
        let on_accent = color(theme.on_accent);
        let ChatPreview {
            name,
            time,
            first,
            second,
            link,
            button,
            counts,
        } = self;
        div()
            .relative()
            .w_full()
            .h(px(BOX_HEIGHT))
            .rounded(px(metrics::RADIUS_SM))
            .bg(color(theme.chat))
            .child(header(&name, &time, HEADER_TOP, (accent, muted)))
            .child(avatar(AVATAR_TOP, muted))
            .child(body(&first, TEXT_TOP, text))
            .child(reactions(
                counts,
                REACTIONS_TOP,
                (accent, color(theme.danger)),
                raised,
                text,
            ))
            .child(header(&name, &time, SECOND_TOP, (accent, muted)))
            .child(avatar(SECOND_AVATAR_TOP, muted))
            .child(link_body(&second, &link, SECOND_TEXT_TOP, (text, color(theme.link))))
            .child(button_face(&button, BUTTON_TOP, accent, on_accent))
            .child(stack([accent, raised, muted]))
    }
}
