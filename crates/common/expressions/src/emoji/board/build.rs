use std::collections::{HashMap, HashSet};

use super::{Group, groups};
use crate::{
    Category, EMOJI_CELL, EMOJI_HEADING, EMOJI_INSET, EMOJI_SECTION_GAP, EmojiItem, EmojiLists,
    EmojiMark, Grid, Rect, Section, columns,
};

#[derive(Default)]
pub struct EmojiBoard {
    pub grid: Grid<EmojiItem, EmojiMark>,
    pub headings: HashMap<usize, usize>,
}

impl EmojiBoard {
    fn section(
        &mut self,
        group: Group,
        starred: &HashSet<&str>,
        folded: &HashSet<String>,
        width: f32,
    ) {
        let Group { heading, cells } = group;
        if cells.is_empty() {
            return;
        }
        let shut = heading
            .as_ref()
            .is_some_and(|(name, _)| folded.contains(name));
        let across = columns(width - 2.0 * EMOJI_INSET, EMOJI_CELL);
        let start = self.grid.height;
        let mut top = start;
        if let Some((name, mark)) = heading {
            self.headings
                .insert(self.grid.tiles.len(), self.grid.sections.len());
            let name_shown = name.clone();
            self.grid.sections.push(Section {
                top: start,
                end: start,
                mark,
                name,
            });
            self.grid.place(
                Rect::new(0.0, top, width, EMOJI_HEADING),
                EmojiItem::Heading(name_shown),
            );
            top += EMOJI_HEADING;
        }
        let shown = if shut { 0 } else { cells.len() };
        for (index, (face, usable)) in cells.into_iter().take(shown).enumerate() {
            let (column, line) = (index % across, index / across);
            let favorite = starred.contains(face.key().as_str());
            let x = EMOJI_INSET + column as f32 * EMOJI_CELL;
            let y = top + line as f32 * EMOJI_CELL;
            let item = EmojiItem::Cell {
                face,
                usable,
                favorite,
            };
            self.grid
                .place(Rect::new(x, y, EMOJI_CELL, EMOJI_CELL), item);
        }
        let end = self.grid.height + EMOJI_SECTION_GAP;
        self.grid.height = end;
        if let Some(last) = self.grid.sections.last_mut()
            && last.top == start
        {
            last.end = end;
        }
    }
}

pub fn emoji_board(
    lists: &EmojiLists,
    catalog: &'static [Category],
    folded: &HashSet<String>,
    width: f32,
) -> EmojiBoard {
    let starred: HashSet<&str> = lists
        .favorites
        .iter()
        .map(|(key, _)| key.as_str())
        .collect();
    let mut board = EmojiBoard::default();
    for group in groups(lists, catalog) {
        board.section(group, &starred, folded, width);
    }
    board
}
