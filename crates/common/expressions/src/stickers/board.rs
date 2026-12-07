use std::{
    collections::{HashMap, HashSet},
    hash::{Hash, Hasher},
};

use selixyyap_core::{application::AppState, chat::Sticker, discord, i18n::tr};

use crate::{
    Grid, Rect, STICKER_BORDER, STICKER_GAP, STICKER_HEADING, STICKER_PADDING, STICKER_SECTION_GAP,
    STICKER_TILE, Section, StickerItem, StickerMark, columns,
};

#[derive(Default)]
pub struct StickerBoard {
    pub grid: Grid<StickerItem, StickerMark>,
    pub headings: HashMap<usize, usize>,
}

struct Listed<'a> {
    id: &'a str,
    name: &'a str,
    stickers: Vec<(&'a Sticker, bool)>,
}

fn mark(state: &AppState, collection: &Listed<'_>) -> StickerMark {
    if collection.id == "frequent" {
        return StickerMark::Clock;
    }
    let server = discord::server_id(collection.id);
    let icon = state
        .servers
        .iter()
        .find(|known| known.id == server)
        .and_then(|server| server.icon.clone());
    match icon {
        Some(url) => StickerMark::Icon(url),
        None => StickerMark::Sticker(
            collection
                .stickers
                .first()
                .map(|(sticker, _)| sticker.picture.clone())
                .unwrap_or_default(),
        ),
    }
}

impl StickerBoard {
    fn section(
        &mut self,
        state: &AppState,
        collection: &Listed<'_>,
        folded: &HashSet<String>,
        width: f32,
    ) {
        let cell = STICKER_TILE + 2.0 * STICKER_BORDER;
        let step = cell + STICKER_GAP;
        let inner = width - 2.0 * STICKER_PADDING;
        let across = columns(inner + STICKER_GAP, step);
        let spread = if across > 1 {
            (inner - across as f32 * cell) / (across - 1) as f32
        } else {
            0.0
        };
        let name = if collection.id == "frequent" {
            tr("picker.emoji.frequently_used").to_owned()
        } else {
            collection.name.to_owned()
        };
        let shut = folded.contains(&name);
        let start = self.grid.height;
        self.headings
            .insert(self.grid.tiles.len(), self.grid.sections.len());
        self.grid.place(
            Rect::new(0.0, start, width, STICKER_HEADING),
            StickerItem::Heading(name.clone()),
        );
        let top = start + STICKER_HEADING;
        let shown = if shut { 0 } else { collection.stickers.len() };
        for (index, (sticker, usable)) in collection.stickers.iter().take(shown).enumerate() {
            let (column, line) = (index % across, index / across);
            let x = STICKER_PADDING + column as f32 * (cell + spread);
            let y = top + line as f32 * step;
            let favorites = &state.stickers.favorites;
            let item = StickerItem::Sticker {
                id: sticker.id.clone(),
                name: sticker.name.clone(),
                picture: sticker.picture.clone(),
                usable: *usable,
                favorite: favorites.iter().any(|known| known.id == sticker.id),
            };
            self.grid
                .place(Rect::new(x, y, cell, cell), item);
        }
        let lines = shown.div_ceil(across);
        let end = top + lines as f32 * step + STICKER_SECTION_GAP;
        self.grid.height = end;
        self.grid.sections.push(Section {
            top: start,
            end,
            mark: mark(state, collection),
            name,
        });
    }
}

pub fn sticker_signature(state: &AppState, nitro: bool) -> u64 {
    let picker = &state.stickers;
    let mut hasher = std::hash::DefaultHasher::new();
    picker.query.hash(&mut hasher);
    for collection in &picker.listed(nitro) {
        (collection.id, collection.name, collection.stickers.len()).hash(&mut hasher);
    }
    for sticker in &picker.favorites {
        sticker.id.hash(&mut hasher);
    }
    hasher.finish()
}

pub fn sticker_board(
    state: &AppState,
    nitro: bool,
    folded: &HashSet<String>,
    width: f32,
) -> StickerBoard {
    let mut board = StickerBoard::default();
    for collection in state.stickers.listed(nitro) {
        let listed = Listed {
            id: collection.id,
            name: collection.name,
            stickers: collection.stickers,
        };
        board.section(state, &listed, folded, width);
    }
    board
}
