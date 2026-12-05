use crate::{GifItem, Grid, Scroll};

const NEAR_END: f32 = 1180.0;

pub type GifAsk = (String, u32, u32);

pub fn gifs_asked(grid: &Grid<GifItem>, scroll: Scroll, margin: f32) -> (Vec<GifAsk>, bool) {
    let mut asked: Vec<GifAsk> = Vec::new();
    for (_, tile) in grid.in_sight(scroll, margin) {
        let src = tile.item.src();
        if src.is_empty() || asked.iter().any(|(known, _, _)| known == src) {
            continue;
        }
        let height = match tile.item {
            GifItem::Gif { .. } => tile.at.height,
            _ => tile.at.height.max(tile.at.width),
        };
        asked.push((src.to_owned(), tile.at.width as u32, height as u32));
    }
    let near_end = scroll.top + scroll.height >= grid.height - NEAR_END;
    (asked, near_end)
}
