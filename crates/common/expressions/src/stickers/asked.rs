use crate::{Grid, Scroll, StickerItem, StickerMark};

pub fn stickers_asked(
    grid: &Grid<StickerItem, StickerMark>,
    scroll: Scroll,
    margin: f32,
) -> Vec<String> {
    let mut asked: Vec<String> = Vec::new();
    for section in &grid.sections {
        if let StickerMark::Sticker(url) = &section.mark
            && !url.is_empty()
            && !asked.contains(url)
        {
            asked.push(url.clone());
        }
    }
    for (_, tile) in grid.in_sight(scroll, margin) {
        if let StickerItem::Sticker { picture, .. } = &tile.item
            && !asked.contains(picture)
        {
            asked.push(picture.clone());
        }
    }
    asked
}

pub fn sticker_icons(grid: &Grid<StickerItem, StickerMark>) -> Vec<String> {
    grid.sections
        .iter()
        .filter_map(|section| match &section.mark {
            StickerMark::Icon(url) => Some(url.clone()),
            _ => None,
        })
        .collect()
}

pub fn first_sticker(grid: &Grid<StickerItem, StickerMark>) -> Option<usize> {
    grid.tiles
        .iter()
        .position(|tile| matches!(tile.item, StickerItem::Sticker { usable: true, .. }))
}
