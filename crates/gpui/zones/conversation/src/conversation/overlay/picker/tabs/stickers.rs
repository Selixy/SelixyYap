use std::collections::HashSet;

use gpui::{
    AnyElement, Context, Corners, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_expressions::{STICKER_BORDER, Scroll, StickerBoard, StickerItem, StickerMark};
use selixyyap_gpui_kit::{Glyph, Icon, Motion, animated, color, metrics, theme};

use super::grid::{MARGIN, heading, placed};
use crate::conversation::overlay::picker::{Picker, pictures::Draw};

pub(in crate::conversation::overlay::picker) fn sticker_mark(
    mark: &StickerMark,
    draw: &mut Draw<'_>,
    side: f32,
) -> AnyElement {
    let (url, motion) = match mark {
        StickerMark::Clock => {
            return Glyph::new(Icon::Clock)
                .size(side.min(metrics::ICON))
                .into_any_element();
        }
        StickerMark::Icon(url) => (url, Motion::Listed),
        StickerMark::Sticker(url) => (url, Motion::StickerChoice),
    };
    div()
        .flex_none()
        .size(px(side))
        .children(draw.picture(url).map(|image| {
            let id = SharedString::from(url.clone());
            let corners = Corners::all(px(metrics::RADIUS_XS));
            animated(id, motion, image, ObjectFit::Contain, corners)
        }))
        .into_any_element()
}

fn sticker(
    (index, active): (usize, bool),
    cell: gpui::Div,
    item: &StickerItem,
    draw: &mut Draw<'_>,
    cx: &Context<'_, Picker>,
) -> AnyElement {
    let StickerItem::Sticker {
        picture, usable, ..
    } = item
    else {
        return cell.into_any_element();
    };
    let usable = *usable;
    let ground = color(theme(cx).active);
    let image = draw.picture(picture).map(|image| {
        let art = animated(
            ("picker-sticker-picture", index),
            Motion::StickerChoice,
            image,
            ObjectFit::Contain,
            Corners::default(),
        );
        div()
            .size_full()
            .when(!usable, |room| room.opacity(metrics::DISABLED_OPACITY))
            .child(art)
    });
    let lock = (!usable).then(|| {
        let glyph = Glyph::new(Icon::Lock).size(metrics::ICON_SMALL);
        div().absolute().bottom_0().right_0().child(glyph)
    });
    cell.id(("picker-sticker", index))
        .rounded(px(metrics::RADIUS_SM))
        .when(active, |cell| cell.bg(ground))
        .when(usable, |cell| cell.cursor_pointer())
        .p(px(STICKER_BORDER))
        .children(image)
        .children(lock)
        .on_hover(cx.listener(move |picker, over, _, cx| picker.point(index, *over, cx)))
        .on_click(cx.listener(move |picker, _, window, cx| {
            picker.press(index, false, window, cx);
        }))
        .into_any_element()
}

pub(in crate::conversation::overlay::picker) fn sticker_tiles(
    board: &StickerBoard,
    draw: &mut Draw<'_>,
    scroll: Scroll,
    folded: &HashSet<String>,
    cx: &Context<'_, Picker>,
) -> Vec<AnyElement> {
    let active = sticker_previewed(board, draw.hover);
    board
        .grid
        .in_sight(scroll, MARGIN)
        .map(|(index, tile)| match &tile.item {
            StickerItem::Heading(name) => {
                let section = board.headings.get(&index);
                let section = section.and_then(|section| board.grid.sections.get(*section));
                let mark =
                    section.map(|section| sticker_mark(&section.mark, draw, metrics::ICON_SMALL));
                let folded = folded.contains(name);
                heading(tile.at, mark, name.clone(), folded, cx)
            }
            item => {
                let shown = (index, active == Some(index));
                sticker(shown, placed(tile.at), item, draw, cx)
            }
        })
        .collect()
}

pub(in crate::conversation::overlay::picker) struct StickerNote {
    pub name: String,
    pub picture: String,
    pub pack: Option<String>,
}

fn sticker_previewed(board: &StickerBoard, hover: Option<usize>) -> Option<usize> {
    hover.or_else(|| {
        board
            .grid
            .tiles
            .iter()
            .position(|tile| matches!(tile.item, StickerItem::Sticker { .. }))
    })
}

pub(in crate::conversation::overlay::picker) fn sticker_preview(
    board: &StickerBoard,
    hover: Option<usize>,
) -> Option<StickerNote> {
    let index = sticker_previewed(board, hover)?;
    let StickerItem::Sticker { name, picture, .. } = &board.grid.tiles.get(index)?.item else {
        return None;
    };
    let section = board
        .headings
        .iter()
        .filter(|(tile, _)| **tile < index)
        .max_by_key(|(tile, _)| **tile)
        .and_then(|(_, section)| board.grid.sections.get(*section));
    let pack = section
        .filter(|section| !matches!(section.mark, StickerMark::Clock))
        .map(|section| section.name.clone());
    Some(StickerNote {
        name: name.clone(),
        picture: picture.clone(),
        pack,
    })
}
