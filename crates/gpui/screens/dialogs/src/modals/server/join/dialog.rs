use gpui::{App, Context, Entity, Window};
use selixyyap_core::{
    application::{Action, Application, ServerStep},
    i18n::tr,
};
use selixyyap_dialogs::JOIN_PLACEHOLDER;
use selixyyap_gpui_kit::TextInput;
use selixyyap_gpui_session::Session;

use super::body::body;
use super::create::body as create_body;
use crate::common::{Answer, Dialog, FieldShape, Host, Sheet, field};

pub(crate) struct Join {
    pub(super) input: Entity<TextInput>,
    pub(super) name: Entity<TextInput>,
    pub(super) from_link: bool,
    pub(super) step: Option<ServerStep>,
}

impl Dialog for Join {
    type Key = bool;

    fn key(app: &Application) -> Option<bool> {
        app.state.join.as_ref().map(|join| join.from_link)
    }

    fn open(session: &Entity<Session>, _: &mut Window, cx: &mut Context<'_, Host<Self>>) -> Self {
        let asked = session.read(cx).app().state.join.as_ref();
        let from_link = asked.is_some_and(|join| join.from_link);
        Self {
            input: field(
                (JOIN_PLACEHOLDER, FieldShape::Line),
                "",
                |_: &mut Self, _| None,
                cx,
            ),
            name: field(
                (tr("server_dialogs.server_name_label"), FieldShape::Line),
                "",
                |_: &mut Self, _| None,
                cx,
            ),
            from_link,
            step: None,
        }
    }

    fn input(&self) -> Option<Entity<TextInput>> {
        match self.step {
            Some(ServerStep::Details) => Some(self.name.clone()),
            Some(_) => None,
            None => (!self.from_link).then(|| self.input.clone()),
        }
    }

    fn answer(&mut self, answer: Answer, app: &Application, cx: &App) -> Option<Action> {
        if let Some(new) = app
            .state
            .join
            .as_ref()
            .and_then(|join| join.creating.as_ref())
        {
            return match answer {
                Answer::Dismiss => Some(Action::CloseJoin),
                Answer::Submit if new.step == ServerStep::Details && !new.saving => {
                    Some(Action::CreateServer(self.name.read(cx).text().to_owned()))
                }
                Answer::Submit | Answer::Step(_) => None,
            };
        }
        let busy = app
            .state
            .join
            .as_ref()
            .is_none_or(|join| join.resolving || join.joining);
        match answer {
            Answer::Dismiss => Some(Action::CloseJoin),
            Answer::Submit if !self.from_link && !busy => {
                Some(Action::FindInvite(self.input.read(cx).text().to_owned()))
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
        let asked = session.read(cx).app().state.join.clone();
        self.step = asked
            .as_ref()
            .and_then(|join| join.creating.as_ref())
            .map(|new| new.step);
        match asked {
            Some(join) => match join.creating.clone() {
                Some(new) => create_body(self, &join, &new, session, cx),
                None => body(self, &join, session, cx),
            },
            None => Sheet::new("join"),
        }
    }
}
