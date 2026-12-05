use std::time::Duration;

use gpui::{App, Context};
use selixyyap_desktop_policy::closes_to_tray;
use selixyyap_desktop_tray::Tray;
use selixyyap_desktop_window::release_memory;

use crate::system::desktop::{Desktop, Running};

const RELEASE_AFTER: Duration = Duration::from_millis(500);

pub fn closing(cx: &mut App) {
    if let Some(running) = cx.try_global::<Running>() {
        let desktop = running.0.clone();
        desktop.update(cx, Desktop::closing);
    }
}

impl Desktop {
    fn closing(&mut self, cx: &mut Context<'_, Self>) {
        let available = self.tray.as_ref().is_some_and(Tray::available);
        let hides = closes_to_tray(self.session.read(cx).layout(), available);
        if !hides {
            tracing::info!("window closed without a tray to close to; quitting");
        }
        cx.keep_running_without_windows(hides);
    }

    pub(in crate::system) fn closed(&mut self, cx: &mut Context<'_, Self>) {
        let open = cx.windows();
        if self
            .window
            .is_some_and(|window| !open.contains(&window.into()))
        {
            self.window = None;
            self.session.update(cx, |session, cx| {
                session.forget_pictures();
                session.set_focused(false, cx);
            });
            self.follow(cx);
            self.release_later(cx);
        }
    }

    pub(in crate::system) fn release_later(&self, cx: &mut Context<'_, Self>) {
        cx.spawn(async move |_, cx| {
            cx.background_executor().timer(RELEASE_AFTER).await;
            release_memory();
        })
        .detach();
    }
}
