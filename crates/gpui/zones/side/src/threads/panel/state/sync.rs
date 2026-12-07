use std::rc::Rc;

use gpui::{Context, Entity, Focusable, Window};
use selixyyap_core::{
    application::AppState,
    i18n::{self, tr},
};
use selixyyap_gpui_session::Session;

use super::ThreadPanel;
use crate::threads::panel::rows::{follow, rows};

fn placeholder(state: &AppState) -> String {
    if state.aside_compose().is_some() {
        return tr("common.write_a_reply").to_owned();
    }
    state.aside_room().map_or_else(String::new, |room| {
        i18n::fill(tr("common.message_3"), &[&room.name])
    })
}

impl ThreadPanel {
    pub(super) fn sync(
        &mut self,
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let state = session.read(cx).state();
        let room = state.aside.as_ref().map(|aside| aside.room.clone());
        let next = rows(state);
        let words = placeholder(state);
        let draft = state.aside_draft().to_owned();
        let editing = state
            .edit()
            .is_some_and(|edit| Some(&edit.room) == room.as_ref());
        let moved = room != self.room;
        if moved {
            self.rows = Rc::new([]);
            self.list.reset(0);
        }
        follow(&self.list, &self.rows, &next);
        let changed = moved || *self.rows != *next;
        self.rows = next;
        self.input.update(cx, |input, cx| {
            if input.text() != draft {
                input.set_text(&draft, cx);
            }
        });
        if words != self.placeholder {
            self.input
                .update(cx, |input, cx| input.set_placeholder(words.clone(), cx));
            self.placeholder = words;
        }
        if moved {
            self.hand_over(room, window, cx);
        } else if self.was_editing && !editing {
            window.focus(&self.input.focus_handle(cx));
        }
        self.was_editing = editing;
        if changed {
            self.report_current(cx);
        }
        cx.notify();
    }

    fn hand_over(&mut self, room: Option<String>, window: &mut Window, cx: &Context<'_, Self>) {
        let input = self.input.focus_handle(cx);
        if room.is_some() {
            if self.room.is_none() {
                self.back = window.focused(cx);
            }
            window.focus(&input);
        } else {
            let held = input.is_focused(window) || self.focus.is_focused(window);
            if let Some(back) = self.back.take().filter(|_| held) {
                window.focus(&back);
            }
        }
        self.room = room;
    }
}
