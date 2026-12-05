use gpui::{App, Context, Entity, Window};
use selixyyap_core::{
    application::{Action, Application},
    i18n::{self, tr},
};
use selixyyap_gpui_kit::ButtonKind;
use selixyyap_gpui_session::Session;

use crate::common::{Answer, Dialog, Host, Sheet, confirming, sending};

pub(crate) struct MoveSync;

impl Dialog for MoveSync {
    type Key = String;

    fn key(app: &Application) -> Option<String> {
        let asked = app.state.move_sync.as_ref();
        asked.map(|asked| asked.channel.clone())
    }

    fn open(_: &Entity<Session>, _: &mut Window, _: &mut Context<'_, Host<Self>>) -> Self {
        Self
    }

    fn answer(&mut self, answer: Answer, _: &Application, _: &App) -> Option<Action> {
        match answer {
            Answer::Dismiss => Some(Action::AnswerMoveSync(None)),
            Answer::Submit => Some(Action::AnswerMoveSync(Some(true))),
            Answer::Step(_) => None,
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let Some(asked) = session.read(cx).app().state.move_sync.as_ref() else {
            return Sheet::new("move-sync");
        };
        let question = i18n::fill(
            tr("common.would_you_like_to_sync_0_permissions_wit"),
            &[&asked.channel, &asked.category],
        );
        let keep = sending(
            "move-keep",
            tr("common.keep_current_permissions"),
            || Action::AnswerMoveSync(Some(false)),
            cx,
        );
        let sync = tr("common.sync_permissions");
        Sheet::new("move-sync")
            .title(tr("common.sync_permissions_2"))
            .subtitle(question)
            .footer(keep)
            .footer(confirming(sync, ButtonKind::Primary, true, cx))
    }
}
