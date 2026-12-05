use gpui::{App, Context, Entity, Window};
use selixyyap_core::{
    application::{Action, Application, INVITE_AGES, INVITE_USES},
    i18n::tr,
};
use selixyyap_gpui_kit::TextInput;
use selixyyap_gpui_session::Session;

use super::body::{body, place_of};
use crate::common::{Answer, Dialog, FieldShape, Host, Sheet, field};

pub(crate) struct Invite {
    pub(super) age: usize,
    pub(super) uses: usize,
    pub(super) copied: Option<String>,
    pub(super) editing: bool,
    pub(super) search: Entity<TextInput>,
    pub(super) sent: Vec<String>,
}

impl Dialog for Invite {
    type Key = ();

    fn key(app: &Application) -> Option<()> {
        app.state.invite.as_ref().map(|_| ())
    }

    fn open(session: &Entity<Session>, _: &mut Window, cx: &mut Context<'_, Host<Self>>) -> Self {
        let asked = session.read(cx).app().state.invite.as_ref();
        let (age, uses) = (
            asked.map_or(0, |invite| place_of(&INVITE_AGES, invite.max_age)),
            asked.map_or(0, |invite| place_of(&INVITE_USES, invite.max_uses)),
        );
        Self {
            age,
            uses,
            copied: None,
            editing: false,
            search: field(
                (tr("server_dialogs.search_friends"), FieldShape::Line),
                "",
                |_: &mut Self, _| None,
                cx,
            ),
            sent: Vec::new(),
        }
    }

    fn input(&self) -> Option<Entity<TextInput>> {
        (!self.editing).then(|| self.search.clone())
    }

    fn answer(&mut self, answer: Answer, _: &Application, _: &App) -> Option<Action> {
        (answer == Answer::Dismiss).then_some(Action::CloseInvite)
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let asked = session.read(cx).app().state.invite.clone();
        match asked {
            Some(invite) => body(self, &invite, session, cx),
            None => Sheet::new("invite"),
        }
    }
}
