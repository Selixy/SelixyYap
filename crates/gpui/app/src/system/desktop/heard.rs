use gpui::Context;
use selixyyap_core::{application::Action, discord::discord_route};
use selixyyap_instance::Launch;

use super::{Desktop, Heard};

impl Desktop {
    pub(super) fn heard(&mut self, heard: Heard, cx: &mut Context<'_, Self>) {
        match heard {
            Heard::Tray(choice) => self.chosen(choice, cx),
            Heard::Opened(room) => {
                self.show(None, cx);
                self.session.update(cx, |session, cx| {
                    session.dispatch(Action::OpenChat(room), cx);
                });
            }
            Heard::Launched(launch) => self.launched(launch, cx),
            Heard::Toggled(action) => self.toggled(action, cx),
            Heard::Keys(status) => tracing::info!(note = status.page_note(), "keybinds"),
        }
    }

    fn launched(&mut self, launch: Launch, cx: &mut Context<'_, Self>) {
        tracing::info!("SelixyYap started again; showing the window");
        if let Some(link) = launch.link {
            if discord_route(&link).is_some() {
                self.pending_link = Some(link);
            } else {
                tracing::warn!("a later start handed SelixyYap a link it can't open");
            }
        }
        self.show(launch.token.as_deref(), cx);
        self.open_pending(cx);
    }
}
