use gpui::{Context, Window};
use selixyyap_core::{
    application::{Action, GifView},
    emoji::composer_text,
};
use selixyyap_expressions::{EmojiItem, GifItem, StickerItem, first_emoji, first_sticker};

use crate::conversation::overlay::picker::{Content, Insert, Picker, PickerTab, Target};

impl Picker {
    pub(in crate::conversation::overlay::picker) fn press(
        &mut self,
        index: usize,
        shift: bool,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let action = match &self.board.content {
            Content::Nothing => None,
            Content::Emoji(board) => match board.grid.tiles.get(index).map(|tile| &tile.item) {
                Some(EmojiItem::Cell {
                    face, usable: true, ..
                }) => return self.place(face.key(), window, cx),
                _ => None,
            },
            Content::Gifs(board) => match board.grid.tiles.get(index).map(|tile| &tile.item) {
                Some(GifItem::Gif { url, .. }) => Some(Action::PickGif {
                    url: url.clone(),
                    insert: shift,
                }),
                Some(GifItem::Favorites(_)) => {
                    return self.show_gifs(Action::ShowGifs(GifView::Favorites), cx);
                }
                Some(GifItem::Trending(_)) => {
                    return self.show_gifs(Action::ShowGifs(GifView::Trending), cx);
                }
                Some(GifItem::Term { name, .. }) => {
                    return self.show_gifs(Action::SearchGifCategory(name.clone()), cx);
                }
                _ => None,
            },
            Content::Stickers(board) => match board.grid.tiles.get(index).map(|tile| &tile.item) {
                Some(StickerItem::Sticker {
                    id, usable: true, ..
                }) => Some(Action::PickSticker(id.clone())),
                _ => None,
            },
        };
        if let Some(action) = action {
            self.send(action, cx);
            self.close(window, cx);
        }
    }

    fn place(&mut self, key: String, window: &mut Window, cx: &mut Context<'_, Self>) {
        let Some(open) = &self.open else {
            return;
        };
        let target = open.request.target.clone();
        self.close(window, cx);
        match target.clone() {
            Target::Composer | Target::Editor => cx.emit(Insert {
                text: composer_text(&key),
                editor: target == Target::Editor,
            }),
            Target::React(item) => self.send(Action::React { item, key }, cx),
        }
    }

    pub(in crate::conversation::overlay::picker) fn show_gifs(
        &mut self,
        action: Action,
        cx: &mut Context<'_, Self>,
    ) {
        self.typed += 1;
        self.send(action, cx);
        let query = self.session.read(cx).state().gifs.query.clone();
        self.board.query.clone_from(&query);
        self.search
            .update(cx, |search, cx| search.set_text(&query, cx));
        self.refresh(cx);
    }

    pub(super) fn first(
        &mut self,
        tab: PickerTab,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if tab == PickerTab::Gifs {
            let text = self.search.read(cx).text().to_owned();
            self.typed += 1;
            self.send(Action::SearchGifs(text), cx);
            return self.refresh(cx);
        }
        self.rebuild(cx);
        let first = match &self.board.content {
            Content::Emoji(board) if !self.board.query.trim().is_empty() => {
                first_emoji(&board.grid)
            }
            Content::Stickers(board) => first_sticker(&board.grid),
            _ => None,
        };
        if let Some(first) = first {
            self.press(first, false, window, cx);
        }
    }
}
