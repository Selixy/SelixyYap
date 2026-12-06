use gpui::{Context, Focusable, Window, point, px};
use selixyyap_core::{application::Action, i18n::tr};

use crate::conversation::overlay::picker::{Board, Picker, PickerTab, Target};

impl Picker {
    pub(super) fn enter(&mut self, tab: PickerTab, cx: &mut Context<'_, Self>) {
        let opening = match tab {
            PickerTab::Emoji => Action::CacheEmojiPictures,
            PickerTab::Gifs => Action::OpenGifs,
            PickerTab::Stickers => Action::OpenStickers,
        };
        self.send(opening, cx);
        let state = self.session.read(cx).state();
        let reacting = self
            .open
            .as_ref()
            .is_some_and(|open| matches!(open.request.target, Target::React(_)));
        let (query, hint) = match tab {
            PickerTab::Emoji if reacting => {
                (String::new(), "picker.emoji.find_the_perfect_reaction")
            }
            PickerTab::Emoji => (String::new(), "picker.emoji.find_the_perfect_emoji"),
            PickerTab::Gifs => (state.gifs.query.clone(), "picker.gifs.search_klipy"),
            PickerTab::Stickers => (
                state.stickers.query.clone(),
                "picker.stickers.find_the_perfect_sticker",
            ),
        };
        self.board = Board::default();
        self.board.query.clone_from(&query);
        self.hover = None;
        self.scroll.set_offset(point(px(0.0), px(0.0)));
        self.rail.set_offset(point(px(0.0), px(0.0)));
        self.search.update(cx, |search, cx| {
            search.set_text(&query, cx);
            search.set_placeholder(tr(hint), cx);
        });
    }

    pub(super) fn leave(&mut self, tab: PickerTab, cx: &mut Context<'_, Self>) {
        let closing = match tab {
            PickerTab::Emoji => Action::KeepEmojiPictures(Vec::new()),
            PickerTab::Gifs => Action::CloseGifs,
            PickerTab::Stickers => Action::CloseStickers,
        };
        self.typed += 1;
        self.send(closing, cx);
    }

    pub(in crate::conversation::overlay::picker) fn switch(
        &mut self,
        tab: PickerTab,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(open) = &mut self.open else {
            return;
        };
        let old = std::mem::replace(&mut open.request.tab, tab);
        if old != tab {
            self.leave(old, cx);
            self.enter(tab, cx);
        }
        window.focus(&self.search.focus_handle(cx));
        cx.notify();
    }
}
