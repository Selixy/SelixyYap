use gpui::{App, Context, Entity, Window};
use selixyyap_core::{
    application::{Action, Application, ChannelAsk},
    chat::{ChannelKind, ChannelSettings},
};
use selixyyap_gpui_kit::TextInput;
use selixyyap_gpui_session::Session;

use super::body::{body, named};
use crate::common::{Answer, Dialog, Host, Sheet};

pub(crate) struct Channel {
    pub(super) name: Entity<TextInput>,
    pub(super) kind: ChannelKind,
    pub(super) private: bool,
    pub(super) named: bool,
}

impl Dialog for Channel {
    type Key = (ChannelAsk, String);

    fn key(app: &Application) -> Option<Self::Key> {
        let asked = app.state.channel_dialog.as_ref();
        asked.map(|asked| (asked.ask.clone(), asked.server.clone()))
    }

    fn open(session: &Entity<Session>, _: &mut Window, cx: &mut Context<'_, Host<Self>>) -> Self {
        named(session, cx)
    }

    fn input(&self) -> Option<Entity<TextInput>> {
        self.named.then(|| self.name.clone())
    }

    fn answer(&mut self, answer: Answer, app: &Application, cx: &App) -> Option<Action> {
        let saving = app
            .state
            .channel_dialog
            .as_ref()
            .is_none_or(|asked| asked.saving);
        match answer {
            Answer::Dismiss => Some(Action::CloseChannelDialog),
            Answer::Submit if !saving => Some(Action::SaveChannel {
                kind: self.kind,
                settings: ChannelSettings {
                    name: self.name.read(cx).text().to_owned(),
                    ..Default::default()
                },
                private: self.private,
            }),
            Answer::Submit | Answer::Step(_) => None,
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let asked = session.read(cx).app().state.channel_dialog.clone();
        match asked {
            Some(asked) => body(self, &asked, cx),
            None => Sheet::new("channel"),
        }
    }
}
