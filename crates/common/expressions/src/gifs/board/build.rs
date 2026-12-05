use selixyyap_core::application::{AppState, GifView};

use super::{favorites, home, results};
use crate::{GifItem, Grid, Masonry, Rect};

const SUGGESTIONS_HEIGHT: f32 = 84.0;
const SUGGESTIONS_UNDER_NOTE: f32 = 96.0;
const SUGGESTIONS_GAP: f32 = 4.0;

pub(super) struct Wall {
    masonry: Masonry,
    grid: Grid<GifItem>,
    pub note: String,
}

impl Wall {
    pub(super) fn tile(&mut self, item: GifItem, height: f32) {
        let (x, y) = self.masonry.place(height);
        self.grid
            .place(Rect::new(x, y, self.masonry.width, height), item);
    }

    pub(super) fn column(&self) -> f32 {
        self.masonry.width
    }

    fn suggestions(&mut self, width: f32) {
        let top = if self.note.is_empty() {
            self.masonry.bottom() + SUGGESTIONS_GAP
        } else {
            SUGGESTIONS_UNDER_NOTE
        };
        let across = width - 2.0 * Masonry::GUTTER;
        let at = Rect::new(Masonry::GUTTER, top, across, SUGGESTIONS_HEIGHT);
        self.grid.place(at, GifItem::Suggestions);
    }
}

pub struct GifBoard {
    pub grid: Grid<GifItem>,
    pub note: String,
}

pub fn gif_board(state: &AppState, width: f32) -> GifBoard {
    let gifs = &state.gifs;
    let mut wall = Wall {
        masonry: Masonry::new(width - 2.0 * Masonry::GUTTER),
        grid: Grid::default(),
        note: String::new(),
    };
    match gifs.view {
        GifView::Home => home(&mut wall, state),
        GifView::Trending | GifView::Search => results(&mut wall, state),
        GifView::Favorites => favorites(&mut wall, state),
    }
    if gifs.view == GifView::Search && !gifs.suggestions.is_empty() {
        wall.suggestions(width);
    }
    let Wall {
        masonry,
        mut grid,
        note,
    } = wall;
    grid.height = grid.height.max(masonry.bottom());
    GifBoard { grid, note }
}
