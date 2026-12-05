use std::ops::Range;

use crate::{EmojiItem, EmojiMark, Face, Grid, Scroll};

const REACH: f32 = 3.0;

pub fn emoji_reached(grid: &Grid<EmojiItem, EmojiMark>, scroll: Scroll) -> Range<usize> {
    let (top, bottom) = (scroll.top, scroll.top + scroll.height);
    let reach = REACH * scroll.height;
    let from = grid
        .tiles
        .partition_point(|tile| tile.at.y + tile.at.height < top - reach);
    let to = grid
        .tiles
        .partition_point(|tile| tile.at.y <= bottom + reach);
    from..to.max(from)
}

pub fn emoji_near(
    grid: &Grid<EmojiItem, EmojiMark>,
    reached: Range<usize>,
    scroll: Scroll,
) -> Vec<&str> {
    let (top, bottom) = (scroll.top, scroll.top + scroll.height);
    let mut near: Vec<(f32, &str)> = grid.tiles[reached]
        .iter()
        .filter_map(|tile| match &tile.item {
            EmojiItem::Cell {
                face: Face::Custom(emoji),
                ..
            } => {
                let away = (top - tile.at.y - tile.at.height)
                    .max(tile.at.y - bottom)
                    .max(0.0);
                Some((away, emoji.picture.as_str()))
            }
            _ => None,
        })
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.into_iter().map(|(_, url)| url).collect()
}

pub fn emoji_icons(grid: &Grid<EmojiItem, EmojiMark>) -> Vec<String> {
    grid.sections
        .iter()
        .filter_map(|section| match &section.mark {
            EmojiMark::Icon(url) => Some(url.clone()),
            EmojiMark::Face(Face::Custom(emoji)) => Some(emoji.picture.clone()),
            _ => None,
        })
        .collect()
}

pub fn first_emoji(grid: &Grid<EmojiItem, EmojiMark>) -> Option<usize> {
    grid.tiles
        .iter()
        .position(|tile| matches!(tile.item, EmojiItem::Cell { usable: true, .. }))
}
