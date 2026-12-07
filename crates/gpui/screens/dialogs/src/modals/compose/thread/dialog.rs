use gpui::{App, AppContext, Context, Entity, Window};
use selixyyap_core::application::{Action, Application};
use selixyyap_gpui_kit::TextInput;
use selixyyap_gpui_session::Session;
use selixyyap_gpui_words::WordBubble;

use super::form::{fields, form};
use crate::common::{Answer, Dialog, Host, Sheet, leaving};

pub(crate) struct NewThread {
    pub(super) name: Entity<TextInput>,
    pub(super) first: Entity<TextInput>,
    pub(super) words: Entity<WordBubble>,
}

impl Dialog for NewThread {
    type Key = (String, Option<String>);

    fn key(app: &Application) -> Option<Self::Key> {
        let asked = app.state.new_thread();
        asked.map(|asked| (asked.room.clone(), asked.message.clone()))
    }

    fn open(session: &Entity<Session>, _: &mut Window, cx: &mut Context<'_, Host<Self>>) -> Self {
        let (name, first) = fields(session, cx);
        let words = cx.new(|cx| WordBubble::new(session.clone(), first.clone(), |_| false, cx));
        Self { name, first, words }
    }

    fn input(&self) -> Option<Entity<TextInput>> {
        Some(self.name.clone())
    }

    fn answer(&mut self, answer: Answer, app: &Application, _: &App) -> Option<Action> {
        let asked = app.state.new_thread().filter(|asked| !asked.starting)?;
        match answer {
            Answer::Dismiss if asked.leaving => Some(Action::StayInNewThread),
            Answer::Dismiss => Some(Action::CloseNewThread),
            Answer::Submit if !asked.leaving => Some(Action::CreateThread),
            Answer::Submit | Answer::Step(_) => None,
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let asked = session.read(cx).app().state.new_thread().cloned();
        match asked {
            Some(asked) if asked.leaving => leaving(
                "new-thread-leaving",
                (|| Action::StayInNewThread, || Action::LeaveNewThread),
                cx,
            ),
            Some(asked) => form(self, &asked, session, cx),
            None => Sheet::new("new-thread"),
        }
    }
}
