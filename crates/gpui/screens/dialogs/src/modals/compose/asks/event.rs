use gpui::{App, Context, Entity, ParentElement, Window};
use selixyyap_chat::Surface;
use selixyyap_core::{
    application::{Action, Application},
    i18n::tr,
};
use selixyyap_gpui_kit::ButtonKind;
use selixyyap_gpui_session::Session;

use crate::common::{Answer, Dialog, Host, Sheet, card, closing, confirming, note, problem};

pub(crate) struct Event;

impl Dialog for Event {
    type Key = Option<String>;

    fn key(app: &Application) -> Option<Self::Key> {
        let asked = app.state.scheduled_event.as_ref();
        asked.map(|asked| asked.event.clone())
    }

    fn open(_: &Entity<Session>, _: &mut Window, _: &mut Context<'_, Host<Self>>) -> Self {
        Self
    }

    fn answer(&mut self, answer: Answer, app: &Application, _: &App) -> Option<Action> {
        let prompt = app.state.event_prompt(false)?;
        match answer {
            Answer::Dismiss => Some(Action::CloseEvent),
            Answer::Submit if !prompt.busy && !prompt.confirm.is_empty() => {
                Some(Action::ToggleEventInterest)
            }
            Answer::Submit | Answer::Step(_) => None,
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let shown = session.read(cx);
        let Some(prompt) = shown.state().event_prompt(shown.twelve_hour()) else {
            return Sheet::new("event");
        };
        let chat = Session::chat(session, Surface::Preview, cx);
        let found = prompt.found.then(|| {
            let details = [prompt.when, prompt.detail];
            card(None, &prompt.name, details, &chat, cx)
        });
        let close = if prompt.confirm.is_empty() {
            tr("common.close")
        } else {
            tr("common.cancel")
        };
        let confirm = (!prompt.confirm.is_empty())
            .then(|| confirming(prompt.confirm, ButtonKind::Primary, !prompt.busy, cx));
        let modal = Sheet::new("event")
            .title(prompt.title)
            .children(found)
            .children((!prompt.description.is_empty()).then(|| note(prompt.description, cx)))
            .children((!prompt.status.is_empty()).then(|| note(prompt.status, cx)))
            .children((!prompt.error.is_empty()).then(|| problem(prompt.error, cx)))
            .footer(closing(close, cx));
        match confirm {
            Some(confirm) => modal.footer(confirm),
            None => modal,
        }
    }
}
