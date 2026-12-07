use gpui::{
    AnyElement, Corners, IntoElement, ObjectFit, ParentElement, SharedString, Styled, div, px,
};
use selixyyap_core::emoji::shortcode_title;
use selixyyap_expressions::{EmojiBoard, EmojiItem, EmojiMark, Face};
use selixyyap_gpui_kit::{Glyph, Icon, Motion, Twemoji, animated, metrics};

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
        Face::Custom(emoji) => room.children(draw.picture(&emoji.picture).map(|image| {
            let id = SharedString::from(emoji.picture.clone());
            animated(
                id,
                Motion::Emoji,
                image,
                ObjectFit::Contain,
                Corners::default(),
            )
        })),
    }
    .into_any_element()
}

pub(in crate::conversation::overlay::picker) fn emoji_mark(
    mark: &EmojiMark,
    draw: &mut Draw<'_>,
    side: f32,
) -> AnyElement {
    let glyph = side.min(metrics::ICON);
    match mark {
        EmojiMark::Star => Glyph::new(Icon::StarFilled).size(glyph).into_any_element(),
        EmojiMark::Clock => Glyph::new(Icon::Clock).size(glyph).into_any_element(),
        EmojiMark::Face(shown) => face(shown, draw, side),
        EmojiMark::Icon(url) => div()
            .flex_none()
            .size(px(side))
            .children(draw.picture(url).map(|image| {
                let id = SharedString::from(url.clone());
                let corners = Corners::all(px(side / 2.0));
                animated(id, Motion::Listed, image, ObjectFit::Cover, corners)
            }))
            .into_any_element(),
    }
}

pub(in crate::conversation::overlay::picker) fn previewed(
    board: &EmojiBoard,
    hover: Option<usize>,
) -> Option<usize> {
    hover.or_else(|| {
        board
            .grid
            .tiles
            .iter()
            .position(|tile| matches!(tile.item, EmojiItem::Cell { .. }))
    })
}

pub(in crate::conversation::overlay::picker) fn emoji_preview(
    board: &EmojiBoard,
    draw: &mut Draw<'_>,
    side: f32,
) -> Option<(AnyElement, String)> {
    let index = previewed(board, draw.hover)?;
    match &board.grid.tiles.get(index)?.item {
        EmojiItem::Cell { face: shown, .. } => {
            let name = shortcode_title(&shown.key());
            Some((face(shown, draw, side), name))
        }
        EmojiItem::Heading(_) => None,
    }
}
