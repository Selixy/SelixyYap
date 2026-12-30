use gpui::Context;

use super::pumps::{pump_events, pump_linking};
use crate::{preferences::needs_backend, session::Session};

impl Session {
    pub(crate) fn follow(&mut self, cx: &mut Context<'_, Self>) {
        if self.client.link_stopped() {
            self.link.linking = None;
        }
        if let Some(events) = self.client.take_events() {
            self.link.events = Some(pump_events(events, true, cx));
        }
        if let Some(events) = self.client.take_saved_accounts() {
            self.link.saved = Some(pump_events(events, false, cx));
        }
        if let Some(progress) = self.client.take_linking() {
            self.link.linking = Some(pump_linking(progress, false, cx));
        }
        if let Some(progress) = self.client.take_signing() {
            self.link.signing = Some(pump_linking(progress, true, cx));
        }
        self.keep();
        self.tell_system(cx);
        self.places.take();
        self.starred.take();
        cx.notify();
    }

    fn keep(&mut self) {
        let started = std::mem::take(&mut self.client.started);
        if started {
            self.layout.remember(&mut self.client.app);
            for action in self.layout.actions().into_iter().filter(needs_backend) {
                self.client.dispatch(action);
            }
        }
        let state = self.client.state();
        let reset = std::mem::replace(&mut self.link.reset, state.reset_version);
        let switched = self.link.selected != state.selected;
        if switched {
            self.link.selected.clone_from(&state.selected);
            self.link.bottom = None;
        }
        if state.account.is_some() && !self.link.offline {
            self.layout
                .keep_uses(self.client.root(), &self.client.app, switched);
        }
        if started || reset != self.link.reset {
            self.announce();
        }
    }
}
