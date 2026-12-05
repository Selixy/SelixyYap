use gpui::Context;
use selixyyap_core::application::Action;

use crate::session::Session;

impl Session {
    pub fn offline(&self) -> bool {
        self.link.offline
    }

    pub fn set_focused(&mut self, focused: bool, cx: &mut Context<'_, Self>) {
        if std::mem::replace(&mut self.link.focused, focused) != focused {
            self.announce();
            self.follow(cx);
        }
    }

    pub fn visible(&mut self, first: usize, last: usize, at_end: bool) {
        self.link.bottom = self.state().selected.clone().filter(|_| at_end);
        let reads = self.reads();
        let reported = self.client.visible(first, last, at_end, reads);
        if !reported && self.state().reading != reads {
            self.client.dispatch(Action::Reading(reads));
        }
    }

    pub(super) fn announce(&mut self) {
        let focused = self.link.focused;
        self.client.dispatch(Action::WindowFocused(focused));
        let reads = self.reads();
        self.client.dispatch(Action::Reading(reads));
    }

    fn reads(&self) -> bool {
        self.link.focused && self.link.bottom.is_some() && self.link.bottom == self.state().selected
    }
}
