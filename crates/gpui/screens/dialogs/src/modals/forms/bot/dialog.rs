use gpui::{App, Context, Entity, ParentElement, Window};
use selixyyap_core::{
    application::{Action, Application},
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, TextInput};
use selixyyap_gpui_session::Session;

use super::fields::{inputs, part};
use crate::common::{Answer, Dialog, Host, Sheet, closing, confirming, problem};

pub(crate) struct Bot {
    pub(super) inputs: Vec<Option<Entity<TextInput>>>,
}

impl Dialog for Bot {
    type Key = (String, String);

    fn key(app: &Application) -> Option<Self::Key> {
        let modal = app.state.interaction_modal.as_ref();
        modal.map(|modal| (modal.id.clone(), modal.custom_id.clone()))
    }

    fn open(session: &Entity<Session>, _: &mut Window, cx: &mut Context<'_, Host<Self>>) -> Self {
        Self {
            inputs: inputs(session, cx),
        }
    }

    fn input(&self) -> Option<Entity<TextInput>> {
        self.inputs.iter().flatten().next().cloned()
    }

    fn answer(&mut self, answer: Answer, app: &Application, _: &App) -> Option<Action> {
        let modal = app.state.interaction_modal.as_ref()?;
        if modal.saving() {
            return None;
        }
        match answer {
            Answer::Dismiss => Some(Action::CloseModal),
            Answer::Submit if modal.supported => Some(Action::SubmitModal),
            Answer::Submit | Answer::Step(_) => None,
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let Some(asked) = session.read(cx).app().state.interaction_modal.clone() else {
            return Sheet::new("bot-form");
        };
        let saving = asked.saving();
        let label = if saving {
            tr("bot_modal.submitting")
        } else {
            tr("bot_modal.submit")
        };
        let ready = asked.supported && !saving;
        let parts: Vec<_> = asked
            .fields
            .iter()
            .enumerate()
            .map(|(index, field)| part(self, (index, field), saving, session, cx))
            .collect();
        let unsupported = (!asked.supported)
            .then(|| problem(tr("bot_modal.this_form_has_a_part_selixyyap_can_t_fil"), cx));
        Sheet::new("bot-form")
            .title(asked.title.clone())
            .children(parts)
            .children(unsupported)
            .children(asked.error.clone().map(|error| problem(error, cx)))
            .footer(closing(tr("common.cancel"), cx).disabled(saving))
            .footer(confirming(label, ButtonKind::Primary, ready, cx))
    }
}
