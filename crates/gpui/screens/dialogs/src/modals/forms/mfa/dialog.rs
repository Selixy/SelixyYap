use gpui::{App, Context, Entity, Task, Window};
use selixyyap_core::{
    application::{Action, Application},
    chat::MfaMethod,
};
use selixyyap_gpui_kit::TextInput;
use selixyyap_gpui_session::Session;

use super::{body::body, secret::code_field, wait::countdown};
use crate::common::{Answer, Dialog, Host, Sheet};

const LAYER: usize = 6;

pub(crate) struct Mfa {
    pub(super) input: Entity<TextInput>,
    pub(super) asks: bool,
    pub(super) left: u32,
    pub(super) _waiting: Option<Task<()>>,
}

impl Dialog for Mfa {
    type Key = (u64, Option<MfaMethod>, bool);

    const LAYER: usize = LAYER;

    fn key(app: &Application) -> Option<Self::Key> {
        let prompt = app.mfa_prompt()?;
        Some((prompt.id, prompt.method, prompt.warning()))
    }

    fn open(session: &Entity<Session>, _: &mut Window, cx: &mut Context<'_, Host<Self>>) -> Self {
        let app = session.read(cx).app();
        let asked = app.mfa_prompt().cloned();
        let warning = asked.as_ref().is_some_and(|prompt| prompt.warning());
        let (left, waiting) = countdown(warning, cx);
        Self {
            input: code_field(asked.as_ref(), cx),
            asks: asked.is_some_and(|prompt| prompt.method.is_some()) && !warning,
            left,
            _waiting: waiting,
        }
    }

    fn input(&self) -> Option<Entity<TextInput>> {
        self.asks.then(|| self.input.clone())
    }

    fn answer(&mut self, answer: Answer, app: &Application, _: &App) -> Option<Action> {
        let ready = app.mfa_prompt().is_some_and(|prompt| prompt.ready());
        match answer {
            Answer::Dismiss => Some(Action::CancelMfa),
            Answer::Submit if ready && self.asks => Some(Action::ConfirmMfa),
            Answer::Submit | Answer::Step(_) => None,
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let asked = session.read(cx).app().mfa_prompt().cloned();
        let Some(prompt) = asked else {
            return Sheet::new("mfa");
        };
        if self.input.read(cx).text() != prompt.code {
            self.input
                .update(cx, |input, cx| input.set_text(&prompt.code, cx));
        }
        body(self, &prompt, cx)
    }
}
