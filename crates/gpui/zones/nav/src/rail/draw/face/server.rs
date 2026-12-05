use gpui::{
    AnyElement, App, FontWeight, IntoElement, ObjectFit, ParentElement, SharedString, Styled,
    StyledImage, div, img, px, relative,
};
use selixyyap_chat::{ChatContext, people::Avatar};
use selixyyap_gpui_kit::{color, metrics, theme};
use selixyyap_look::server_initials;

use super::folder_face;
use crate::rail::model::{Kind, Tile};

pub(crate) struct Square<'a> {
    pub(crate) icon: Option<&'a str>,
    pub(crate) letters: SharedString,
    pub(crate) side: f32,
    pub(crate) radius: f32,
    pub(crate) selected: bool,
}

pub(crate) fn square(square: Square<'_>, chat: &ChatContext, cx: &App) -> AnyElement {
    let picture = square.icon.and_then(|url| chat.pictures.get(url));
    if let Some(picture) = picture {
        return img(picture)
            .size(px(square.side))
            .rounded(px(square.radius))
            .object_fit(ObjectFit::Cover)
            .into_any_element();
    }
    let colors = theme(cx);
    let (ground, ink) = if square.selected {
        (colors.accent, colors.on_accent)
    } else {
        (colors.raised, colors.text)
    };
    div()
        .size(px(square.side))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(square.radius))
        .bg(color(ground))
        .text_color(color(ink))
        .text_size(px(square.side / 3.0))
        .line_height(relative(1.0))
        .font_weight(FontWeight::MEDIUM)
        .child(square.letters)
        .into_any_element()
}

pub fn server_icon(
    icon: Option<&str>,
    name: &str,
    side: f32,
    radius: f32,
    chat: &ChatContext,
    cx: &App,
) -> AnyElement {
    let letters = server_initials(name).into();
    square(
        Square {
            icon,
            letters,
            side,
            radius,
            selected: false,
        },
        chat,
        cx,
    )
}

pub(crate) fn tile_face(tile: &Tile, chat: &ChatContext, cx: &App) -> AnyElement {
    let avatar = || {
        Avatar::new(
            SharedString::from(format!("rail-face-{}", tile.id)),
            tile.name.clone(),
            chat.clone(),
        )
        .size(metrics::RAIL_ICON)
        .picture(tile.icon.as_deref())
        .ground(color(theme(cx).sidebar))
    };
    match &tile.kind {
        Kind::Direct => avatar().into_any_element(),
        Kind::Group(network) => avatar().logo(Some(*network)).into_any_element(),
        Kind::Server => square(
            Square {
                icon: tile.icon.as_deref(),
                letters: server_initials(&tile.name).into(),
                side: metrics::RAIL_ICON,
                radius: metrics::RADIUS_MD,
                selected: tile.marks.selected,
            },
            chat,
            cx,
        ),
        Kind::Folder {
            open,
            tint,
            preview,
        } => folder_face(*open, *tint, preview, chat, cx),
    }
}
