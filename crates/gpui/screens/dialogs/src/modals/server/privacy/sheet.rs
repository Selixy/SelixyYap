use gpui::{App, Context, Entity, ParentElement, Window};
use selixyyap_core::{
    application::{Action, Application},
    i18n::tr,
    selixyyap_discord::privacy::{Change, Scope},
};
use selixyyap_gpui_session::Session;

use crate::common::{Answer, Check, Dialog, Host, Sheet, clicked, closing};

pub(crate) struct ServerPrivacy;

impl Dialog for ServerPrivacy {
    type Key = String;

    fn key(app: &Application) -> Option<String> {
        app.state.server_privacy.clone()
    }

    fn open(_: &Entity<Session>, _: &mut Window, _: &mut Context<'_, Host<Self>>) -> Self {
        Self
    }

    fn answer(&mut self, answer: Answer, _: &Application, _: &App) -> Option<Action> {
        match answer {
            Answer::Dismiss | Answer::Submit => Some(Action::CloseServerPrivacy),
            Answer::Step(_) => None,
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let state = session.read(cx).state();
        let Some(guild) = state.server_privacy.clone() else {
            return Sheet::new("server-privacy");
        };
        let privacy = &state.discord_privacy;
        let allowed = privacy.dms_allowed(Some(&guild));
        let requests = privacy.message_requests(Some(&guild));
        let dms_guild = guild.clone();
        let dms = Check::new(
            "server-privacy-dms",
            tr("settings.messaging.allow_dms_from_other_server_members"),
            allowed,
        )
        .on_click(clicked(
            move |_: &mut ServerPrivacy| {
                Some(Action::ChangePrivacy(Change::DirectMessages(
                    Scope::Server(dms_guild.clone()),
                    !allowed,
                )))
            },
            cx,
        ));
        let requests_guild = guild;
        let asks = Check::new(
            "server-privacy-requests",
            tr("settings.messaging.message_requests_2"),
            requests,
        )
        .detail(tr(
            "settings.messaging.filter_messages_from_server_members_you",
        ))
        .on_click(clicked(
            move |_: &mut ServerPrivacy| {
                allowed.then(|| {
                    Action::ChangePrivacy(Change::MessageRequests(
                        Scope::Server(requests_guild.clone()),
                        !requests,
                    ))
                })
            },
            cx,
        ));
        Sheet::new("server-privacy")
            .title(tr("settings.messaging.server_privacy"))
            .child(dms)
            .child(asks)
            .footer(closing(tr("common.done"), cx))
    }
}
