use gpui::{App, Context, Entity, UniformListScrollHandle};
use selixyyap_gpui_kit::TextInput;
use selixyyap_gpui_session::Session;
use selixyyap_suggest::{Caret, Suggestions};

use crate::conversation::common::{drawn, editing, live};

pub(in crate::composer) struct Suggest {
    pub(in crate::composer::suggest) session: Entity<Session>,
    pub(in crate::composer::suggest) input: Entity<TextInput>,
    pub(in crate::composer::suggest) found: Suggestions,
    pub(in crate::composer::suggest) editing: bool,
    pub(in crate::composer::suggest) list: UniformListScrollHandle,
    seen: Option<(Option<String>, String, usize)>,
}

impl Suggest {
    pub(in crate::composer) fn new(
        session: Entity<Session>,
        input: Entity<TextInput>,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        cx.observe(&input, Self::follow).detach();
        cx.observe(&session, Self::refresh).detach();
        Self {
            session,
            input,
            found: Suggestions::default(),
            editing: false,
            list: UniformListScrollHandle::new(),
            seen: None,
        }
    }

    fn follow(&mut self, input: Entity<TextInput>, cx: &mut Context<'_, Self>) {
        let (text, at) = {
            let input = input.read(cx);
            (input.text().to_owned(), input.cursor())
        };
        let state = self.session.read(cx).state();
        let editing = editing(state);
        let seen = Some((state.selected.clone(), text.clone(), at));
        if editing != self.editing {
            self.editing = editing;
            self.found.forget_dismissed();
        } else if self.seen == seen {
            return;
        }
        self.seen = seen;
        let caret = Caret {
            text: &text,
            at,
            commanding: !editing && state.command_draft().is_some(),
            drawn,
        };
        let found = &mut self.found;
        live(&self.session, cx, |live| found.moved(live, &caret));
        cx.notify();
    }

    pub(in crate::composer::suggest) fn commands_listed(&self, cx: &App) -> bool {
        let session = self.session.read(cx);
        !self.editing && (session.slash_suggestions() || session.state().command_draft().is_some())
    }

    fn refresh(&mut self, session: Entity<Session>, cx: &mut Context<'_, Self>) {
        self.found.sync_mentions(session.read(cx).state());
        cx.notify();
    }
}
