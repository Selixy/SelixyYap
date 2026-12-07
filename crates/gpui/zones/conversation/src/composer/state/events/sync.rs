use gpui::{Context, Entity, Focusable, Window};
use selixyyap_gpui_session::Session;

use crate::composer::{Composer, Facts, Mode};

impl Composer {
    pub(in crate::composer::state) fn sync(
        &mut self,
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let app = session.read(cx).app();
        let state = &app.state;
        let (facts, wanted) = if self.inline {
            let text = state.edit().map_or("", |edit| edit.text.as_str());
            (Facts::inline(app), text)
        } else {
            (Facts::of(app), state.draft())
        };
        let replaced = (self.input.read(cx).text() != wanted).then(|| wanted.to_owned());
        if let Some(text) = replaced {
            self.input.update(cx, |input, cx| input.set_text(&text, cx));
        }
        if facts == self.facts {
            return;
        }
        let moved = if self.inline {
            facts.edited != self.facts.edited
        } else {
            let closed = facts.edited.is_none() && self.facts.edited.is_some();
            closed || facts.room != self.facts.room || facts.banner != self.facts.banner
        };
        if moved && facts.mode == Mode::Writing {
            window.focus(&self.input.focus_handle(cx));
        }
        if facts.placeholder != self.facts.placeholder {
            self.input.update(cx, |input, cx| {
                input.set_placeholder(facts.placeholder.clone(), cx);
            });
        }
        self.facts = facts;
        cx.notify();
    }
}
