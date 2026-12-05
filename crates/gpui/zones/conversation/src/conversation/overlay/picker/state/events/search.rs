use std::time::Duration;

use gpui::{Context, Entity, Window, point, px};
use selixyyap_core::application::{Action, GifView};
use selixyyap_gpui_kit::{TextInput, TextInputEvent};

use crate::conversation::overlay::picker::{Picker, PickerTab};

const PAUSE: Duration = Duration::from_millis(250);

impl Picker {
    pub(in crate::conversation::overlay::picker) fn typed(
        &mut self,
        _: &Entity<TextInput>,
        event: &TextInputEvent,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(tab) = self.open.as_ref().map(|open| open.request.tab) else {
            return;
        };
        match event {
            TextInputEvent::Changed => self.search(tab, cx),
            TextInputEvent::Submitted => self.first(tab, window, cx),
            TextInputEvent::Cancelled => {
                let home = self.session.read(cx).state().gifs.view == GifView::Home;
                if tab == PickerTab::Gifs && !home {
                    self.back(cx);
                } else {
                    self.close(window, cx);
                }
            }
        }
    }

    fn search(&mut self, tab: PickerTab, cx: &mut Context<'_, Self>) {
        let text = self.search.read(cx).text().to_owned();
        self.board.query.clone_from(&text);
        self.typed += 1;
        match tab {
            PickerTab::Emoji => self.refresh(cx),
            PickerTab::Stickers => {
                self.send(Action::SearchStickers(text), cx);
                self.refresh(cx);
            }
            PickerTab::Gifs if self.session.read(cx).state().gifs.view == GifView::Favorites => {
                self.send(Action::SearchGifs(text), cx);
                self.refresh(cx);
            }
            PickerTab::Gifs => self.search_later(text, cx),
        }
    }

    fn search_later(&self, text: String, cx: &Context<'_, Self>) {
        let typed = self.typed;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PAUSE).await;
            this.update(cx, |picker, cx| {
                if picker.typed == typed {
                    picker.send(Action::SearchGifs(text), cx);
                    picker.refresh(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn refresh(&mut self, cx: &mut Context<'_, Self>) {
        self.scroll.set_offset(point(px(0.0), px(0.0)));
        self.board.stale();
        cx.notify();
    }

    pub(in crate::conversation::overlay::picker) fn back(&mut self, cx: &mut Context<'_, Self>) {
        self.typed += 1;
        self.board.query.clear();
        self.search.update(cx, |search, cx| search.clear(cx));
        self.send(Action::ShowGifs(GifView::Home), cx);
        self.refresh(cx);
    }
}
