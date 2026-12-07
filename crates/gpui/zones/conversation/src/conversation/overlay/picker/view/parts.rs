use std::collections::HashSet;

use gpui::{
    AnyElement, Context, Corners, IntoElement, ObjectFit, ParentElement, ScrollHandle, Styled, div,
    px,
};
use selixyyap_core::i18n::{self, tr};
use selixyyap_expressions::{EmojiBoard, EmojiMark, Face, GifBoard, Scroll, StickerBoard};
use selixyyap_gpui_kit::{Motion, Scrollbar, animated, color, metrics, plain_theme};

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
    folded: &'a HashSet<String>,
}

fn emoji(
    board: &EmojiBoard,
    draw: &mut Draw<'_>,
    view: &View<'_>,
    cx: &Context<'_, Picker>,
) -> Parts {
    let sections = board.grid.sections.iter();
    let marks = sections
        .map(|section| {
            (
                emoji_mark(&section.mark, draw, MARK),
                section.name.clone(),
                matches!(section.mark, EmojiMark::Star),
            )
        })
        .collect();
    let unicode = board
        .grid
        .sections
        .iter()
        .position(|section| matches!(section.mark, EmojiMark::Face(Face::Unicode(_))));
    let grid = if board.grid.tiles.is_empty() {
        let typed = view.query.trim();
        note(i18n::fill(tr("picker.emoji.no_emoji_match"), &[&typed]), cx)
    } else {
        let tiles = emoji_tiles(board, draw, view.scroll, view.folded, cx);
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
        rail: Some(rail(
            marks,
            board.grid.current(view.scroll),
            unicode,
            view.rail,
            cx,
        )),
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
                false,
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
        let tiles = sticker_tiles(board, draw, view.scroll, view.folded, cx);
        scrolled(view.grid, Scrollbar::Thin, board.grid.height, tiles)
    };
    let foot = sticker_preview(board, draw.hover).map(|note| {
        let face = draw.picture(&note.picture).map(|image| {
            let art = animated(
                "picker-sticker-foot",
                Motion::StickerChoice,
                image,
                ObjectFit::Contain,
                Corners::default(),
            );
            div().size(px(MARK)).child(art).into_any_element()
        });
        sticker_foot(face, note.name, note.pack, cx)
    });
    Parts {
        rail: Some(rail(
            marks,
            board.grid.current(view.scroll),
            None,
            view.rail,
            cx,
        )),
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
        .bg(color(plain_theme(cx).chat))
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
            folded: &self.folded,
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
