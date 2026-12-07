use gpui::{Context, point, px};
use selixyyap_core::{application::Action, emoji::discord_name};
use selixyyap_expressions::{EmojiItem, GifItem, StickerItem};

use crate::conversation::overlay::picker::{Content, Picker};

impl Picker {
    pub(in crate::conversation::overlay::picker) fn star(
        &self,
        index: usize,
        cx: &mut Context<'_, Self>,
    ) {
        let action = match &self.board.content {
            Content::Nothing => None,
            Content::Emoji(board) => match board.grid.tiles.get(index).map(|tile| &tile.item) {
                Some(EmojiItem::Cell { face, .. }) => {
                    discord_name(&face.key()).map(Action::FavoriteEmoji)
                }
                _ => None,
            },
            Content::Gifs(board) => match board.grid.tiles.get(index).map(|tile| &tile.item) {
                Some(GifItem::Gif { url, .. }) => Some(Action::FavoriteGif(url.clone())),
                _ => None,
            },
            Content::Stickers(board) => match board.grid.tiles.get(index).map(|tile| &tile.item) {
                Some(StickerItem::Sticker { id, .. }) => Some(Action::FavoriteSticker(id.clone())),
                _ => None,
            },
        };
        if let Some(action) = action {
            self.send(action, cx);
        }
    }

    pub(in crate::conversation::overlay::picker) fn point(
        &mut self,
        index: usize,
        over: bool,
        cx: &mut Context<'_, Self>,
    ) {
        if over {
            self.hover = Some(index);
        } else if self.hover == Some(index) {
            self.hover = None;
        } else {
            return;
        }
        cx.notify();
    }

    pub(in crate::conversation::overlay::picker) fn jump(
        &mut self,
        section: usize,
        cx: &mut Context<'_, Self>,
    ) {
        if !self.search.read(cx).text().is_empty() {
            self.search.update(cx, |search, cx| search.clear(cx));
            self.board.query.clear();
            if matches!(self.board.content, Content::Stickers(_)) {
                self.send(Action::SearchStickers(String::new()), cx);
            }
            self.board.stale();
            self.rebuild(cx);
        }
        let top = match &self.board.content {
            Content::Emoji(board) => board.grid.section_top(section),
            Content::Stickers(board) => board.grid.section_top(section),
            Content::Nothing | Content::Gifs(_) => None,
        };
        self.scroll
            .set_offset(point(px(0.0), px(-top.unwrap_or(0.0))));
        cx.notify();
    }

    pub(in crate::conversation::overlay::picker) fn fold(
        &mut self,
        name: String,
        cx: &mut Context<'_, Self>,
    ) {
        if !self.folded.remove(&name) {
            self.folded.insert(name);
        }
        self.board.redo();
        cx.notify();
    }
}
