use gpui::Context;
use selixyyap_gpui_kit::metrics;
use selixyyap_expressions::{
    EmojiBoard, EmojiLists, GifBoard, PICKER_HEIGHT, PICKER_WIDTH, RAIL_WIDTH, REACTION_HEIGHT,
    REACTION_WIDTH, Scroll, StickerBoard, catalog, emoji_board, gif_board, gif_signature,
    sticker_board, sticker_signature,
};

use crate::conversation::{
    common::drawn,
    overlay::picker::{Picker, PickerTab, Target},
};

const LIST_INSET: f32 = 10.0;

#[derive(Default)]
pub(in crate::conversation::overlay::picker) enum Content {
    #[default]
    Nothing,
    Emoji(EmojiBoard),
    Gifs(GifBoard),
    Stickers(StickerBoard),
}

#[derive(Default)]
pub(in crate::conversation::overlay::picker) struct Board {
    pub content: Content,
    pub asked: u64,
    pub query: String,
    signature: Option<u64>,
    fresh: bool,
}

impl Board {
    pub(in crate::conversation::overlay::picker) fn stale(&mut self) {
        self.fresh = false;
    }

    pub(in crate::conversation::overlay::picker) fn redo(&mut self) {
        self.signature = None;
        self.fresh = false;
    }
}

impl Picker {
    pub(in crate::conversation::overlay::picker) fn size(&self) -> (f32, f32) {
        if self.open.as_ref().is_some_and(|open| open.tabs) {
            let edges = 2.0 * metrics::BORDER;
            (PICKER_WIDTH - edges, PICKER_HEIGHT - edges)
        } else {
            (REACTION_WIDTH, REACTION_HEIGHT)
        }
    }

    pub(in crate::conversation::overlay::picker) fn visible(&self) -> Scroll {
        let height = f32::from(self.scroll.bounds().size.height);
        Scroll {
            top: -f32::from(self.scroll.offset().y),
            height: if height > 0.0 { height } else { PICKER_HEIGHT },
        }
    }

    pub(in crate::conversation::overlay::picker) fn grid_width(&self, tab: PickerTab) -> f32 {
        let (width, _) = self.size();
        match tab {
            PickerTab::Gifs => width,
            PickerTab::Emoji => width - RAIL_WIDTH,
            PickerTab::Stickers => width - RAIL_WIDTH - LIST_INSET,
        }
    }

    pub(in crate::conversation::overlay::picker) fn rebuild(&mut self, cx: &Context<'_, Self>) {
        let Some(open) = &self.open else {
            return;
        };
        if std::mem::replace(&mut self.board.fresh, true) {
            return;
        }
        let tab = open.request.tab;
        let width = self.grid_width(tab);
        let app = self.session.read(cx).app();
        let known = self.board.signature;
        let (signature, content) = match tab {
            PickerTab::Emoji => {
                let reacting = matches!(open.request.target, Target::React(_));
                let lists = EmojiLists::of(app, self.search.read(cx).text(), reacting);
                let signature = lists.signature();
                let content = (known != Some(signature))
                    .then(|| Content::Emoji(emoji_board(&lists, catalog(drawn), &self.folded, width)));
                (signature, content)
            }
            PickerTab::Gifs => {
                let signature = gif_signature(&app.state);
                let content =
                    (known != Some(signature)).then(|| Content::Gifs(gif_board(&app.state, width)));
                (signature, content)
            }
            PickerTab::Stickers => {
                let nitro = app.discord_nitro();
                let signature = sticker_signature(&app.state, nitro);
                let content = (known != Some(signature)).then(|| {
                    Content::Stickers(sticker_board(&app.state, nitro, &self.folded, width))
                });
                (signature, content)
            }
        };
        if let Some(content) = content {
            self.board.signature = Some(signature);
            self.board.content = content;
            self.hover = None;
        }
    }
}
