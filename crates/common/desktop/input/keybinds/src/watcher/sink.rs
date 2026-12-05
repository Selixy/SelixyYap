use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use selixyyap_core::keybinds::Action;

pub type Toggled = Arc<dyn Fn(Action) + Send + Sync>;

#[derive(Clone)]
pub(crate) struct Sink {
    pub(crate) toggled: Toggled,
}

impl Sink {
    pub(crate) fn act(&self, action: Action, down: bool) {
        match action {
            Action::Unassigned => {}
            Action::PushToTalk => selixyyap_core::push_to_talk::hold(down),
            Action::PushToMute => selixyyap_core::push_to_talk::hold_mute(down),
            toggles if down => (self.toggled)(toggles),
            _ => {}
        }
    }
}

pub(crate) static PAUSED: AtomicBool = AtomicBool::new(false);

pub fn pause(paused: bool) {
    PAUSED.store(paused, Ordering::Relaxed);
}
