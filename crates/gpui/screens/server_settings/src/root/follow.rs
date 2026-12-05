use std::time::Duration;

use gpui::{Context, Window};
use selixyyap_core::application::AppState;

use super::{Local, ServerSettings};
use crate::{
    common::{Fields, server_fields},
    pages::{channel_fields, rename_fields},
};

const WARNING: Duration = Duration::from_millis(900);

fn open_key(state: &AppState) -> Option<(String, u32)> {
    if let Some(channel) = &state.channel_settings {
        return Some((format!("channel {}", channel.room), channel.nudge));
    }
    let server = state.server_settings.as_ref()?;
    Some((format!("server {}", server.server), server.nudge))
}

impl ServerSettings {
    pub(crate) fn follow(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let open = open_key(self.session.read(cx).state());
        let key = open.as_ref().map(|(key, _)| key.clone());
        if key != self.shown {
            self.switch(key.is_some(), window, cx);
            self.shown = key;
            self.local.nudge = open.as_ref().map_or(0, |(_, nudge)| *nudge);
            cx.notify();
        }
        let Some((_, nudge)) = open else {
            return;
        };
        if nudge != self.local.nudge {
            self.local.nudge = nudge;
            self.warn(cx);
        }
        let app = self.session.read(cx).app();
        let mut wants = server_fields(app);
        wants.extend(channel_fields(app));
        wants.extend(rename_fields(&self.local));
        Fields::sync(self, wants, window, cx);
        cx.notify();
    }

    fn switch(&mut self, opens: bool, window: &mut Window, cx: &mut Context<'_, Self>) {
        let was = self.shown.is_some();
        self.local = Local::default();
        self.fields = Fields::default();
        if opens && !was {
            self.before = window.focused(cx);
        }
        if opens {
            window.focus(&self.focus);
        } else if let Some(before) = self.before.take() {
            window.focus(&before);
        } else {
            window.blur();
        }
    }

    fn warn(&mut self, cx: &mut Context<'_, Self>) {
        let timer = cx.background_executor().timer(WARNING);
        self.local.warned = Some(cx.spawn(async move |screen, cx| {
            timer.await;
            screen
                .update(cx, |screen, cx| {
                    screen.local.warned = None;
                    cx.notify();
                })
                .ok();
        }));
    }
}
