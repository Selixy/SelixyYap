use gpui::{
    AnyElement, App, IntoElement, ParentElement, SharedString, Styled, div, prelude::FluentBuilder,
    px,
};
use selixyyap_chat::{ChatContext, people::Avatar};
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};

use crate::rail::model::{Activity, Preview};

fn activity_row(icon: Icon, people: &[Preview], chat: &ChatContext, cx: &App) -> AnyElement {
    let colors = theme(cx);
    let faces = people
        .iter()
        .take(metrics::SIDE_TOOLTIP_FACES)
        .enumerate()
        .map(|(at, person)| {
            let id = SharedString::from(format!("rail-tip-face-{at}-{}", person.name));
            let face = Avatar::new(id, person.name.clone(), chat.clone())
                .size(metrics::SIDE_TOOLTIP_FACE)
                .picture(person.icon.as_deref())
                .ground(color(colors.tooltip));
            div()
                .when(at > 0, |face| {
                    face.ml(px(-metrics::SIDE_TOOLTIP_FACE_OVERLAP))
                })
                .child(face)
        });
    let glyph = Glyph::new(icon)
        .size(metrics::ICON_MEDIUM)
        .color(color(colors.secondary));
    div()
        .flex()
        .items_center()
        .mt(px(metrics::SPACE_XS))
        .child(div().flex_none().mr(px(metrics::SPACE_XS)).child(glyph))
        .children(faces)
        .into_any_element()
}

pub(super) fn activity_rows(activity: &Activity, chat: &ChatContext, cx: &App) -> Vec<AnyElement> {
    [
        (Icon::Volume2, &activity.voice),
        (Icon::ScreenShare, &activity.stream),
    ]
    .into_iter()
    .filter(|(_, people)| !people.is_empty())
    .map(|(icon, people)| activity_row(icon, people, chat, cx).into_any_element())
    .collect()
}
