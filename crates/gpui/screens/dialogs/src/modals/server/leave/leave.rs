use gpui::{App, Context, Entity, ParentElement, Window};
use selixyyap_core::{
    application::{Action, Application},
    i18n::tr,
};
use selixyyap_dialogs::leave_words;
use selixyyap_gpui_kit::ButtonKind;
use selixyyap_gpui_session::Session;

use crate::common::{Answer, Check, Dialog, Host, Sheet, clicked, closing, confirming, problem};

pub(crate) struct Leave;

impl Dialog for Leave {
    type Key = String;

    fn key(app: &Application) -> Option<String> {
        app.state.leave.as_ref().map(|leave| leave.place.clone())
    }

    fn open(_: &Entity<Session>, _: &mut Window, _: &mut Context<'_, Host<Self>>) -> Self {
        Self
    }

    fn answer(&mut self, answer: Answer, app: &Application, _: &App) -> Option<Action> {
        let leaving = app.state.leave.as_ref().is_none_or(|leave| leave.leaving);
        match answer {
            Answer::Dismiss => Some(Action::CloseLeave),
            Answer::Submit if !leaving => Some(Action::Leave),
            Answer::Submit | Answer::Step(_) => None,
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let Some(leave) = session.read(cx).app().state.leave.clone() else {
            return Sheet::new("leave");
        };
        let words = leave_words(&leave);
        let silent = words.can_silence.then(|| {
            let label = tr("server_dialogs.leave_without_notifying_other_members");
            Check::new("leave-silent", label, leave.silent)
                .on_click(clicked(|_: &mut Self| Some(Action::ToggleSilentLeave), cx))
        });
        Sheet::new("leave")
            .title(words.title)
            .subtitle(words.question)
            .children(silent)
            .children(leave.error.map(|error| problem(error, cx)))
            .footer(closing(tr("common.cancel"), cx))
            .footer(confirming(
                words.confirm,
                ButtonKind::Danger,
                !leave.leaving,
                cx,
            ))
    }
}
