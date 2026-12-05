use std::{path::Path, sync::Arc};

use gpui::Context;
use selixyyap_core::chat::Alert;
use selixyyap_desktop_notify::{Notifier, Style};
use selixyyap_desktop_policy::{alert_plan, play};
use selixyyap_desktop_transfer::picture;
use selixyyap_gpui_session::SystemEvent;
use tokio::sync::mpsc::UnboundedSender;

use crate::system::desktop::{Desktop, Heard};

pub fn start_notifier(heard: UnboundedSender<Heard>, root: &Path) -> Notifier {
    let opened = move |room| {
        let _ = heard.send(Heard::Opened(room));
    };
    Notifier::start(Arc::new(opened), root)
}

impl Desktop {
    pub(in crate::system) fn told(&mut self, event: &SystemEvent, cx: &mut Context<'_, Self>) {
        match event {
            SystemEvent::Sound(sound) => {
                let session = self.session.read(cx);
                play(session.state(), session.layout(), *sound);
            }
            SystemEvent::Alert(alert) => self.alert(alert, cx),
            SystemEvent::CopiedPicture(bytes) => picture(bytes.clone()),
        }
    }

    fn alert(&self, alert: &Alert, cx: &mut Context<'_, Self>) {
        let session = self.session.read(cx);
        let focused = self.window.is_some() && session.focused();
        let plan = alert_plan(alert, focused, session.state(), session.layout());
        if let Some(sound) = plan.sound {
            play(session.state(), session.layout(), sound);
        }
        if let Some(text) = plan.notification {
            self.notifier.show(alert.clone(), Style { text });
        }
    }
}
