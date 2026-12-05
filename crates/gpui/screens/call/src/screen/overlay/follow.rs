use gpui::Context;
use selixyyap_call::{follow_ring, on_ready, voice_ready};
use selixyyap_desktop_policy::ring_silenced;

use super::CallOverlay;
use crate::common::{dispatch, join_prefs};

impl CallOverlay {
    pub(super) fn follow(&mut self, cx: &mut Context<'_, Self>) {
        let silenced = ring_silenced(self.session.read(cx).layout());
        let (unmute, deafen) = join_prefs(&self.session, cx);
        let state = self.session.read(cx).state();
        follow_ring(&mut self.ringer, state, silenced);
        let ready = voice_ready(&state.voice);
        let was = std::mem::replace(&mut self.ready, ready);
        let action = (ready && !was)
            .then(|| on_ready(&state.voice, unmute, deafen))
            .flatten();
        if let Some(action) = action {
            dispatch(&self.session, action, cx);
        }
    }
}
