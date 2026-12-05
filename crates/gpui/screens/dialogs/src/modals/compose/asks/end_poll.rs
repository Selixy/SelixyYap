use gpui::{App, Context, Entity, Window};
use selixyyap_core::{
    application::{Action, Application},
    i18n::tr,
};
use selixyyap_gpui_kit::ButtonKind;
use selixyyap_gpui_session::Session;

use crate::common::{Answer, Dialog, Host, Sheet, closing, confirming};

pub(crate) struct EndPoll;

impl Dialog for EndPoll {
    type Key = String;

    fn key(app: &Application) -> Option<String> {
        app.state.confirm_end_poll.clone()
    }

    fn open(_: &Entity<Session>, _: &mut Window, _: &mut Context<'_, Host<Self>>) -> Self {
        Self
    }

    fn answer(&mut self, answer: Answer, _: &Application, _: &App) -> Option<Action> {
        match answer {
            Answer::Dismiss => Some(Action::CancelEndPoll),
            Answer::Submit => Some(Action::EndPoll),
            Answer::Step(_) => None,
        }
    }

    fn view(
        &mut self,
        _: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let end = tr("common.end_poll_now");
        Sheet::new("end-poll")
            .title(end)
            .subtitle(tr("polls.end_the_poll_now_this_will_close_it_imme"))
            .footer(closing(tr("common.cancel"), cx))
            .footer(confirming(end, ButtonKind::Danger, true, cx))
    }
}
