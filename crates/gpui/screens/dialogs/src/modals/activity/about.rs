use gpui::{App, Context, Entity, ParentElement, Window};
use selixyyap_core::{
    application::{Action, Application},
    i18n::tr,
};
use selixyyap_gpui_session::Session;

use super::lines::what_you_can_do;
use crate::common::{Answer, Dialog, Host, Sheet};

pub(crate) struct ActivityAbout;

impl Dialog for ActivityAbout {
    type Key = bool;

    fn key(app: &Application) -> Option<bool> {
        app.state.activity_about.then_some(true)
    }

    fn open(_: &Entity<Session>, _: &mut Window, _: &mut Context<'_, Host<Self>>) -> Self {
        Self
    }

    fn answer(&mut self, answer: Answer, _: &Application, _: &App) -> Option<Action> {
        match answer {
            Answer::Dismiss | Answer::Submit => Some(Action::ActivityAbout(false)),
            Answer::Step(_) => None,
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        Sheet::new("activity-about")
            .title(tr("members.about_recent_activity"))
            .subtitle(tr("members.keep_up_with_what_your_friends_are_doing"))
            .child(what_you_can_do(session, cx))
    }
}
