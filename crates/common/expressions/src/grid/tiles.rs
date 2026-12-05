use super::{Rect, Scroll};

pub struct Tile<T> {
    pub at: Rect,
    pub item: T,
}

pub struct Section<S> {
    pub top: f32,
    pub end: f32,
    pub mark: S,
    pub name: String,
}

pub struct Grid<T, S = ()> {
    pub tiles: Vec<Tile<T>>,
    pub sections: Vec<Section<S>>,
    pub height: f32,
}

impl<T, S> Default for Grid<T, S> {
    fn default() -> Self {
        Self {
            tiles: Vec::new(),
            sections: Vec::new(),
            height: 0.0,
        }
    }
}

impl<T, S> Grid<T, S> {
    pub fn place(&mut self, at: Rect, item: T) {
        self.height = self.height.max(at.y + at.height);
        self.tiles.push(Tile { at, item });
    }

    pub fn in_sight(&self, scroll: Scroll, margin: f32) -> impl Iterator<Item = (usize, &Tile<T>)> {
        let (from, to) = (scroll.top - margin, scroll.top + scroll.height + margin);
        self.tiles
            .iter()
            .enumerate()
            .filter(move |(_, tile)| tile.at.y + tile.at.height >= from && tile.at.y <= to)
    }

    pub fn current(&self, scroll: Scroll) -> Option<usize> {
        self.sections
            .iter()
            .position(|section| scroll.top >= section.top - 1.0 && scroll.top < section.end - 1.0)
    }

    pub fn section_top(&self, index: usize) -> Option<f32> {
        self.sections.get(index).map(|section| section.top)
    }
}
