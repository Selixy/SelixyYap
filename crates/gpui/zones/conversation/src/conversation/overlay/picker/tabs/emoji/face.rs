use gpui::{
    AnyElement, IntoElement, ObjectFit, ParentElement, Styled, StyledImage, div, img, px,
};
use selixyyap_core::emoji::shortcode_title;
use selixyyap_expressions::{EmojiBoard, EmojiItem, EmojiMark, Face};
use selixyyap_gpui_kit::{Glyph, Icon, Twemoji, metrics};

use crate::conversation::overlay::picker::pictures::Draw;

pub(super) fn face(face: &Face, draw: &mut Draw<'_>, side: f32) -> AnyElement {
    let room = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(side));
    match face {
        Face::Unicode(key) => room.child(Twemoji::new(*key, side)),
        Face::Custom(emoji) => room.children(
            draw.picture(&emoji.picture)
                .map(|image| img(image).size_full().object_fit(ObjectFit::Contain)),
        ),
    }
    .into_any_element()
}

pub(in crate::conversation::overlay::picker) fn emoji_mark(
    mark: &EmojiMark,
    draw: &mut Draw<'_>,
    side: f32,
) -> AnyElement {
    match mark {
        EmojiMark::Star => Glyph::new(Icon::StarFilled).size(metrics::ICON).into_any_element(),
        EmojiMark::Clock => Glyph::new(Icon::Clock).size(metrics::ICON).into_any_element(),
        EmojiMark::Face(shown) => face(shown, draw, side),
        EmojiMark::Icon(url) => div()
            .flex_none()
            .size(px(side))
            .children(
                draw.picture(url)
                    .map(|image| img(image).size_full().rounded_full()),
            )
            .into_any_element(),
    }
}

pub(in crate::conversation::overlay::picker) fn emoji_preview(
    board: &EmojiBoard,
    draw: &mut Draw<'_>,
    side: f32,
) -> Option<(AnyElement, String)> {
    match &board.grid.tiles.get(draw.hover?)?.item {
        EmojiItem::Cell { face: shown, .. } => {
            let name = shortcode_title(&shown.key());
            Some((face(shown, draw, side), name))
        }
        EmojiItem::Heading(_) => None,
    }
}
