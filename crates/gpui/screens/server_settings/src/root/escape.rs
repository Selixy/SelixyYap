use gpui::Context;
use selixyyap_core::application::Action;
use selixyyap_server_settings::{channel_cancel, server_cancel};

use super::ServerSettings;

impl ServerSettings {
    pub(crate) fn dispatch(&mut self, action: Action, cx: &mut Context<'_, Self>) {
        self.session
            .update(cx, |session, cx| session.dispatch(action, cx));
    }

    pub(crate) fn escape(&mut self, cx: &mut Context<'_, Self>) {
        if self.local.menu.take().is_some()
            || self.local.scale.take().is_some()
            || self.local.checkout.take().is_some()
            || self.local.perks.take().is_some()
            || std::mem::take(&mut self.local.learn)
        {
            cx.notify();
            return;
        }
        let state = self.session.read(cx).state();
        let channel = state.channel_settings.as_ref().map(channel_cancel);
        let action = match (channel, &state.server_settings) {
            (Some(input), _) => Action::ChannelSettings(input),
            (None, Some(core)) => {
                server_cancel(core).map_or(Action::CloseServerSettings, Action::from)
            }
            (None, None) => return,
        };
        if matches!(action, Action::CloseServerSettings) {
            self.commit_rename(cx);
        }
        self.dispatch(action, cx);
    }
}
