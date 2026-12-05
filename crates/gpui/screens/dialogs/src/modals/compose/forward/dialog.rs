use gpui::{App, Context, Entity, ParentElement, Styled, Window, px};
use selixyyap_core::{
    application::{Action, Application},
    i18n::tr,
};
use selixyyap_dialogs::{forward_empty, forward_hint, forward_label, forward_slowed};
use selixyyap_gpui_kit::{ButtonKind, Scroller, TextInput};
use selixyyap_gpui_session::Session;

use super::list::rows;
use crate::common::{Answer, Dialog, FieldShape, Host, Sheet, confirming, field, note, problem};

const LIST_HEIGHT: f32 = 300.0;

pub(crate) struct Forward {
    search: Entity<TextInput>,
    note: Entity<TextInput>,
}

impl Dialog for Forward {
    type Key = (String, String);

    fn key(app: &Application) -> Option<Self::Key> {
        let asked = app.state.forwarding.as_ref();
        asked.map(|asked| (asked.room.clone(), asked.item.clone()))
    }

    fn open(session: &Entity<Session>, _: &mut Window, cx: &mut Context<'_, Host<Self>>) -> Self {
        let asked = session.read(cx).state().forwarding.clone();
        let written = asked.map(|asked| asked.note).unwrap_or_default();
        let searched = |_: &mut Self, query| Some(Action::SearchForward(query));
        let search = (tr("common.search"), FieldShape::Line);
        let added = (tr("forward.add_an_optional_message"), FieldShape::Line);
        Self {
            search: field(search, "", searched, cx),
            note: field(added, &written, |_: &mut Self, _| None, cx),
        }
    }

    fn input(&self) -> Option<Entity<TextInput>> {
        Some(self.search.clone())
    }

    fn answer(&mut self, answer: Answer, app: &Application, cx: &App) -> Option<Action> {
        let chosen = !app.state.forwarding.as_ref()?.chosen.is_empty();
        match answer {
            Answer::Dismiss => Some(Action::CloseForward),
            Answer::Submit if chosen => Some(Action::Forward(self.note.read(cx).text().to_owned())),
            Answer::Submit | Answer::Step(_) => None,
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let state = session.read(cx).state();
        let Some(asked) = state.forwarding.clone() else {
            return Sheet::new("forward");
        };
        let chosen = asked.chosen.len();
        let slowed = forward_slowed(state, self.note.read(cx).text());
        let empty = state
            .forward_places()
            .is_empty()
            .then(|| forward_empty(state))
            .flatten();
        let list = Scroller::new("forward-list")
            .h(px(LIST_HEIGHT))
            .children(rows(&asked, session, cx))
            .children(empty.map(|words| note(words, cx)));
        Sheet::new("forward")
            .title(tr("forward.forward_to"))
            .subtitle(forward_hint(chosen))
            .child(self.search.clone())
            .child(list)
            .child(note(asked.quote.clone(), cx).truncate())
            .child(self.note.clone())
            .children(slowed.map(|words| note(words, cx)))
            .children(asked.error.map(|error| problem(error, cx)))
            .footer(confirming(
                forward_label(chosen),
                ButtonKind::Primary,
                chosen > 0,
                cx,
            ))
    }
}
