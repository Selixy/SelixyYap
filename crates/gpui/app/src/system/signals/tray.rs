use std::sync::Arc;

use gpui::Context;
use selixyyap_core::{application::Action, voice::Command};
use selixyyap_desktop_policy::unread;
use selixyyap_desktop_tray::{Choice, Shown, Tray, take_activation_token};
use tokio::sync::mpsc::UnboundedSender;

use crate::system::desktop::{Desktop, Heard};

pub fn start_tray(heard: UnboundedSender<Heard>) -> Option<Tray> {
    Tray::start(Arc::new(move |choice| {
        let _ = heard.send(Heard::Tray(choice));
    }))
}

impl Desktop {
    pub(in crate::system) fn follow_tray(&self, cx: &mut Context<'_, Self>) {
        let Some(tray) = &self.tray else {
            return;
        };
        let session = self.session.read(cx);
        let state = session.state();
        tray.show(Shown {
            unread: unread(state, session.layout()),
            call: state.voice.active(),
        });
    }

    pub(in crate::system) fn chosen(&mut self, choice: Choice, cx: &mut Context<'_, Self>) {
        match choice {
            Choice::Open => self.show(take_activation_token().as_deref(), cx),
            Choice::Disconnect => self.session.update(cx, |session, cx| {
                session.dispatch(Action::Voice(Command::Leave), cx);
            }),
            Choice::Quit => cx.quit(),
            Choice::Available => {
                let available = self.tray.as_ref().is_some_and(Tray::available);
                if self.window.is_none() && !available {
                    tracing::info!("the tray went; opening the window");
                    self.show(None, cx);
                }
            }
        }
    }
}
