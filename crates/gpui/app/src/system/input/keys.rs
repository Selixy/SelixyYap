use std::sync::Arc;

use gpui::Context;
use selixyyap_desktop_keybinds::{Action, Watched, Watcher};
use selixyyap_desktop_policy::watched;

use crate::system::desktop::{Desktop, Heard};

#[derive(Default)]
pub struct Keys {
    watched: Vec<Watched>,
    watcher: Option<Watcher>,
}

impl Desktop {
    pub(in crate::system) fn follow_keys(&mut self, cx: &mut Context<'_, Self>) {
        let session = self.session.read(cx);
        let wanted = watched(session.layout());
        if wanted == self.keys.watched {
            return;
        }
        self.keys.watcher = None;
        self.keys.watched.clone_from(&wanted);
        if wanted.is_empty() {
            return;
        }
        let (toggles, told) = (self.heard.clone(), self.heard.clone());
        self.keys.watcher = Some(Watcher::start(
            wanted,
            session.runtime(),
            Arc::new(move |action| {
                let _ = toggles.send(Heard::Toggled(action));
            }),
            move |status| {
                let _ = told.send(Heard::Keys(status));
            },
        ));
    }

    pub(in crate::system) fn toggled(&mut self, action: Action, cx: &mut Context<'_, Self>) {
        tracing::debug!(?action, "keybind toggled");
        match action {
            Action::ToggleMute => selixyyap_gpui_call::toggle_audio(&self.session, false, cx),
            Action::ToggleDeafen => selixyyap_gpui_call::toggle_audio(&self.session, true, cx),
            Action::ToggleVoiceMode => self
                .session
                .update(cx, |session, cx| session.toggle_voice_mode(cx)),
            Action::Unassigned | Action::PushToTalk | Action::PushToMute => {}
        }
    }
}
