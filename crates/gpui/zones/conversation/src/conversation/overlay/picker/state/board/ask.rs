use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};

use gpui::{Context, Window};
use selixyyap_core::application::{Action, Application};
use selixyyap_expressions::{
    EmojiBoard, Scroll, emoji_icons, emoji_near, emoji_reached, gifs_asked, sticker_icons,
    stickers_asked,
};

use super::Content;
use crate::conversation::overlay::picker::{Picker, tabs::MARGIN};

fn missing<'a>(app: &Application, urls: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    urls.into_iter()
        .filter(|url| {
            !url.is_empty() && !app.state.pictures.contains_key(*url) && !app.picture_requested(url)
        })
        .map(str::to_owned)
        .collect()
}

fn near(board: &EmojiBoard, scroll: Scroll) -> Vec<String> {
    let reached = emoji_reached(&board.grid, scroll);
    emoji_near(&board.grid, reached, scroll)
        .into_iter()
        .map(str::to_owned)
        .chain(emoji_icons(&board.grid))
        .collect()
}

fn emoji_actions(app: &Application, near: Vec<String>) -> Vec<Action> {
    let first = missing(app, near.iter().map(String::as_str));
    vec![
        Action::LoadPicturesFirst(first),
        Action::KeepEmojiPictures(near),
    ]
}

fn actions(app: &Application, content: &Content, scroll: Scroll) -> (u64, Vec<Action>) {
    let hasher = BuildHasherDefault::<DefaultHasher>::default();
    match content {
        Content::Nothing => (0, Vec::new()),
        Content::Emoji(board) => {
            let near = near(board, scroll);
            (hasher.hash_one(&near), emoji_actions(app, near))
        }
        Content::Gifs(board) => {
            let (shown, near_end) = gifs_asked(&board.grid, scroll, MARGIN);
            let key = hasher.hash_one((&shown, near_end));
            (key, vec![Action::GifsShown { shown, near_end }])
        }
        Content::Stickers(board) => {
            let shown = stickers_asked(&board.grid, scroll, MARGIN);
            let icons = sticker_icons(&board.grid);
            let icons = missing(app, icons.iter().map(String::as_str));
            let key = hasher.hash_one((&shown, &icons));
            let actions = vec![Action::LoadPictures(icons), Action::StickersShown(shown)];
            (key, actions)
        }
    }
}

impl Picker {
    pub(in crate::conversation::overlay::picker) fn ask(
        &mut self,
        _: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.open.is_none() {
            return;
        }
        let scroll = self.visible();
        let app = self.session.read(cx).app();
        let (key, actions) = actions(app, &self.board.content, scroll);
        if key == self.board.asked {
            return;
        }
        self.board.asked = key;
        for action in actions {
            match &action {
                Action::LoadPictures(urls) | Action::LoadPicturesFirst(urls) if urls.is_empty() => {
                }
                _ => self.send(action, cx),
            }
        }
    }
}
