// La confirmation pour retirer un ami, demandée par le cœur tant que la boîte est ouverte.

use gpui::{App, Context, Entity, Window};
use selixyyap_core::{
    application::{Action, Application, PersonAsk},
    i18n::{self, tr},
};
use selixyyap_gpui_kit::ButtonKind;
use selixyyap_gpui_session::Session;

use crate::common::{Answer, Dialog, Host, Sheet, closing, confirming};

pub(crate) struct Unfriend;

impl Dialog for Unfriend {
    type Key = String;

    fn key(app: &Application) -> Option<String> {
        let asked = app.state.person_dialog.as_ref();
        asked
            .filter(|asked| asked.ask == PersonAsk::Unfriend)
            .map(|asked| asked.user.clone())
    }

    fn open(_: &Entity<Session>, _: &mut Window, _: &mut Context<'_, Host<Self>>) -> Self {
        Self
    }

    fn answer(&mut self, answer: Answer, _: &Application, _: &App) -> Option<Action> {
        match answer {
            Answer::Dismiss => Some(Action::ClosePersonDialog),
            Answer::Submit => Some(Action::AnswerPerson(String::new())),
            Answer::Step(_) => None,
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let Some(asked) = session.read(cx).app().state.person_dialog.clone() else {
            return Sheet::new("unfriend");
        };
        let question = i18n::fill(tr("person_menu.remove_as_a_friend"), &[&asked.name]);
        Sheet::new("unfriend")
            .title(tr("common.remove_friend"))
            .subtitle(question)
            .footer(closing(tr("common.cancel"), cx))
            .footer(confirming(
                tr("common.remove_friend"),
                ButtonKind::Danger,
                true,
                cx,
            ))
    }
}
