use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    StatefulInteractiveElement, Styled, StyledImage, div, img, prelude::FluentBuilder, px,
};
use selixyyap_expressions::{STICKER_BORDER, Scroll, StickerBoard, StickerItem, StickerMark};
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};

use super::grid::{MARGIN, heading, placed};
use crate::conversation::overlay::picker::{Picker, pictures::Draw};

pub(in crate::conversation::overlay::picker) fn sticker_mark(
    mark: &StickerMark,
    draw: &mut Draw<'_>,
    side: f32,
) -> AnyElement {
    let url = match mark {
        StickerMark::Clock => return Glyph::new(Icon::Clock).size(side).into_any_element(),
        StickerMark::Icon(url) | StickerMark::Sticker(url) => url,
    };
    div()
        .flex_none()
        .size(px(side))
        .children(draw.picture(url).map(|image| {
            img(image)
                .size_full()
                .rounded(px(metrics::RADIUS_XS))
                .object_fit(ObjectFit::Contain)
        }))
        .into_any_element()
}

fn sticker(
    index: usize,
    cell: gpui::Div,
    item: &StickerItem,
    draw: &mut Draw<'_>,
    cx: &Context<'_, Picker>,
) -> AnyElement {
    let StickerItem::Sticker {
        picture,
        usable,
        ..
    } = item
    else {
        return cell.into_any_element();
    };
    let usable = *usable;
    let theme = theme(cx);
    let hover = color(theme.hover);
    let image = draw.picture(picture).map(|image| {
        img(image)
            .size_full()
            .object_fit(ObjectFit::Contain)
            .when(!usable, |image| image.opacity(metrics::DISABLED_OPACITY))
    });
    let lock = (!usable).then(|| {
        let glyph = Glyph::new(Icon::Lock).size(metrics::ICON_SMALL);
        div().absolute().bottom_0().right_0().child(glyph)
    });
    cell.id(("picker-sticker", index))
        .rounded(px(metrics::RADIUS_SM))
        .hover(move |style| style.bg(hover))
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
    cx: &Context<'_, Picker>,
) -> Vec<AnyElement> {
    let ink = color(theme(cx).text);
    board
        .grid
        .in_sight(scroll, MARGIN)
        .map(|(index, tile)| match &tile.item {
            StickerItem::Heading(name) => {
                let section = board.headings.get(&index);
                let section = section.and_then(|section| board.grid.sections.get(*section));
                let mark =
                    section.map(|section| sticker_mark(&section.mark, draw, metrics::ICON_SMALL));
                heading(tile.at, mark, name.clone(), ink).into_any_element()
            }
            item => sticker(index, placed(tile.at), item, draw, cx),
        })
        .collect()
}

pub(in crate::conversation::overlay::picker) struct StickerNote {
    pub name: String,
    pub picture: String,
    pub pack: Option<String>,
}

pub(in crate::conversation::overlay::picker) fn sticker_preview(
    board: &StickerBoard,
    hover: Option<usize>,
) -> Option<StickerNote> {
    let tiles = &board.grid.tiles;
    let index = hover.or_else(|| {
        tiles
            .iter()
            .position(|tile| matches!(tile.item, StickerItem::Sticker { .. }))
    })?;
    let StickerItem::Sticker { name, picture, .. } = &tiles.get(index)?.item else {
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
