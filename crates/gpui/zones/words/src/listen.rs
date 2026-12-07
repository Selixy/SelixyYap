use gpui::{Context, Entity};
use selixyyap_plugins::{Capability, Offers};

use crate::WordBubble;

impl WordBubble {
    pub fn is_listening(&self) -> bool {
        self.listening.is_some()
    }

    pub(super) fn listen(&mut self, offers: &Entity<Offers>, cx: &mut Context<'_, Self>) {
        let offered = offers.read(cx).of(Capability::Words).is_some();
        if offered == self.listening.is_some() {
            return;
        }
        self.listening =
            offered.then(|| cx.observe(&self.input, |bubble, _, cx| bubble.follow(cx)));
        if !offered {
            self.seen = None;
            self.bubble.clear();
            self.show(cx);
        }
    }
}
