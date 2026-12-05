use gpui::{
    AnyElement, Context, IntoElement, ParentElement, ScrollHandle, Styled, div, img, px,
};
use selixyyap_core::i18n::{self, tr};
use selixyyap_expressions::{EmojiBoard, GifBoard, Scroll, StickerBoard};
use selixyyap_gpui_kit::{Scrollbar, metrics};

use super::{
    chrome::{foot, sticker_foot},
    rail::{MARK, rail},
};
use crate::conversation::overlay::picker::{
    Content, Picker, Target,
    pictures::Draw,
    tabs::{
        emoji_mark, emoji_preview, emoji_tiles, gif_tiles, note, scrolled, sticker_mark,
        sticker_preview, sticker_tiles,
    },
};

#[derive(Default)]
pub(super) struct Parts {
    pub rail: Option<AnyElement>,
    pub grid: Option<AnyElement>,
    pub foot: Option<AnyElement>,
}

struct View<'a> {
    scroll: Scroll,
    grid: &'a ScrollHandle,
    rail: &'a ScrollHandle,
    query: &'a str,
    reacting: bool,
}

fn emoji(
    board: &EmojiBoard,
    draw: &mut Draw<'_>,
    view: &View<'_>,
    cx: &Context<'_, Picker>,
) -> Parts {
    let sections = board.grid.sections.iter();
    let marks = sections
        .map(|section| (emoji_mark(&section.mark, draw, MARK), section.name.clone()))
        .collect();
    let grid = if board.grid.tiles.is_empty() {
        let typed = view.query.trim();
        note(i18n::fill(tr("picker.emoji.no_emoji_match"), &[&typed]), cx)
    } else {
        let tiles = emoji_tiles(board, draw, view.scroll, cx);
        scrolled(view.grid, Scrollbar::Thin, board.grid.height, tiles)
    };
    let prompt = if view.reacting {
        "picker.emoji.pick_an_emoji_to_react_with"
    } else {
        "picker.emoji.pick_an_emoji_for_your_message"
    };
    let foot = match emoji_preview(board, draw, metrics::EMOJI_PREVIEW) {
        Some((face, name)) => foot(Some(face), name, true, cx),
        None => foot(None, tr(prompt).to_owned(), false, cx),
    };
    Parts {
        rail: Some(rail(marks, board.grid.current(view.scroll), view.rail, cx)),
        grid: Some(grid),
        foot: Some(foot),
    }
}

fn stickers(
    board: &StickerBoard,
    draw: &mut Draw<'_>,
    view: &View<'_>,
    cx: &Context<'_, Picker>,
) -> Parts {
    let sections = board.grid.sections.iter();
    let marks = sections
        .map(|section| {
            (
                sticker_mark(&section.mark, draw, MARK),
                section.name.clone(),
            )
        })
        .collect();
    let grid = if board.grid.tiles.is_empty() {
        let error = draw.app.state.stickers.error.clone();
        let words = error.unwrap_or_else(|| {
            if view.query.trim().is_empty() {
                String::new()
            } else {
                tr("picker.stickers.no_stickers_match_your_search").into()
            }
        });
        note(words, cx)
    } else {
        let tiles = sticker_tiles(board, draw, view.scroll, cx);
        scrolled(view.grid, Scrollbar::Thin, board.grid.height, tiles)
    };
    let foot = sticker_preview(board, draw.hover).map(|note| {
        let face = draw
            .picture(&note.picture)
            .map(|image| img(image).size(px(MARK)).into_any_element());
        sticker_foot(face, note.name, note.pack, cx)
    });
    Parts {
        rail: Some(rail(marks, board.grid.current(view.scroll), view.rail, cx)),
        grid: Some(grid),
        foot,
    }
}

fn gifs(board: &GifBoard, draw: &mut Draw<'_>, view: &View<'_>, cx: &Context<'_, Picker>) -> Parts {
    let tiles = gif_tiles(board, draw, view.scroll, cx);
    let grid = scrolled(view.grid, Scrollbar::ThinFade, board.grid.height, tiles);
    let over = (!board.note.is_empty()).then(|| {
        let words = note(board.note.clone(), cx);
        div().absolute().top_0().left_0().w_full().child(words)
    });
    let grid = div()
        .relative()
        .flex()
        .flex_col()
        .size_full()
        .child(grid)
        .children(over);
    Parts {
        grid: Some(grid.into_any_element()),
        ..Parts::default()
    }
}

impl Picker {
    pub(super) fn parts(&mut self, cx: &Context<'_, Self>) -> Parts {
        let scroll = self.visible();
        let app = self.session.read(cx).app();
        let target = self.open.as_ref().map(|open| &open.request.target);
        let view = View {
            scroll,
            grid: &self.scroll,
            rail: &self.rail,
            query: &self.board.query,
            reacting: matches!(target, Some(Target::React(_))),
        };
        let mut draw = Draw {
            app,
            shelf: &mut self.shelf,
            hover: self.hover,
        };
        match &self.board.content {
            Content::Nothing => Parts::default(),
            Content::Emoji(board) => emoji(board, &mut draw, &view, cx),
            Content::Stickers(board) => stickers(board, &mut draw, &view, cx),
            Content::Gifs(board) => gifs(board, &mut draw, &view, cx),
        }
    }
}
