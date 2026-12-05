use gpui::{App, Context, Entity, Window};
use selixyyap_core::{
    application::{Action, Application, PollEdit},
    i18n::tr,
};
use selixyyap_gpui_kit::TextInput;
use selixyyap_gpui_session::Session;

use super::{answers::follow, form::form};
use crate::common::{Answer, Dialog, FieldShape, Host, Sheet, field};

pub(crate) struct Poll {
    pub(super) question: Entity<TextInput>,
    pub(super) answers: Vec<(u32, Entity<TextInput>)>,
}

impl Dialog for Poll {
    type Key = String;

    fn key(app: &Application) -> Option<String> {
        app.state
            .poll_draft
            .as_ref()
            .map(|draft| draft.room.clone())
    }

    fn open(_: &Entity<Session>, _: &mut Window, cx: &mut Context<'_, Host<Self>>) -> Self {
        let typed = |_: &mut Self, text| Some(Action::EditPoll(PollEdit::Question(text)));
        let shape = (
            tr("switcher.what_question_do_you_want_to_ask"),
            FieldShape::Line,
        );
        Self {
            question: field(shape, "", typed, cx),
            answers: Vec::new(),
        }
    }

    fn input(&self) -> Option<Entity<TextInput>> {
        Some(self.question.clone())
    }

    fn answer(&mut self, answer: Answer, _: &Application, _: &App) -> Option<Action> {
        match answer {
            Answer::Dismiss => Some(Action::ClosePollDraft),
            Answer::Submit => Some(Action::PostPoll),
            Answer::Step(_) => None,
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let Some(draft) = session.read(cx).app().state.poll_draft.clone() else {
            return Sheet::new("poll");
        };
        follow(self, &draft, cx);
        form(self, &draft, cx)
    }
}
