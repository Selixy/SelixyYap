use selixyyap_core::{application::AppState, i18n::tr};

use super::Wall;
use crate::GifItem;

const HOME_TILE: f32 = 110.0;
const HOME_PLACEHOLDERS: usize = 8;
const PLACEHOLDERS: usize = 16;

fn placeholders(wall: &mut Wall, count: usize) {
    for index in 0..count {
        wall.tile(
            GifItem::Placeholder,
            120.0 + ((index * 37 + 11) % 100) as f32,
        );
    }
}

fn height(column: f32, width: u32, height: u32) -> f32 {
    if width == 0 || height == 0 {
        column
    } else {
        column * (height as f32 / width as f32)
    }
}

pub(super) fn home(wall: &mut Wall, state: &AppState) {
    let gifs = &state.gifs;
    if gifs.categories.is_empty() && gifs.home_loading {
        for _ in 0..HOME_PLACEHOLDERS {
            wall.tile(GifItem::Placeholder, HOME_TILE);
        }
        return;
    }
    let newest = state
        .shown_favorite_gifs()
        .first()
        .map(|favorite| favorite.src.clone());
    wall.tile(GifItem::Favorites(newest.unwrap_or_default()), HOME_TILE);
    let trending = gifs.trending_preview.as_ref().map(|gif| gif.src.clone());
    wall.tile(GifItem::Trending(trending.unwrap_or_default()), HOME_TILE);
    for category in &gifs.categories {
        let term = GifItem::Term {
            name: category.name.clone(),
            src: category.src.clone(),
        };
        wall.tile(term, HOME_TILE);
    }
    if let Some(error) = &gifs.home_error {
        wall.note.clone_from(error);
    }
}

pub(super) fn results(wall: &mut Wall, state: &AppState) {
    let gifs = &state.gifs;
    if gifs.loading {
        placeholders(wall, PLACEHOLDERS);
        return;
    }
    if let Some(error) = &gifs.error {
        wall.note.clone_from(error);
    } else if gifs.results.is_empty() {
        wall.note = tr("picker.gifs.no_gifs_match_your_search").into();
    }
    for gif in &gifs.results {
        let item = GifItem::Gif {
            url: gif.url.clone(),
            src: gif.src.clone(),
            favorite: state.is_favorite_gif(&gif.url),
        };
        wall.tile(item, height(wall.column(), gif.width, gif.height));
    }
}

pub(super) fn favorites(wall: &mut Wall, state: &AppState) {
    let Some(all) = &state.favorite_gifs else {
        placeholders(wall, PLACEHOLDERS / 2);
        return;
    };
    let shown = state.shown_favorite_gifs();
    if all.is_empty() {
        wall.note = tr("picker.gifs.click_the_star_in_the_corner_of_a_gif_to").into();
    } else if shown.is_empty() {
        wall.note = tr("picker.gifs.no_favorite_gifs_match_your_search").into();
    }
    for favorite in shown {
        let item = GifItem::Gif {
            url: favorite.url.clone(),
            src: favorite.src.clone(),
            favorite: true,
        };
        wall.tile(item, height(wall.column(), favorite.width, favorite.height));
    }
}
