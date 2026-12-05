use std::time::Duration;

use gpui::{Context, Entity, Subscription, Task, Window};
use selixyyap_call::{Since, time_call};
use selixyyap_gpui_session::Session;

use crate::{
    common::observe_prefs,
    panels::{PopupHost, Popups},
};

const TICK: Duration = Duration::from_secs(1);

pub struct VoiceDock {
    pub(super) session: Entity<Session>,
    pub(super) since: Since,
    popups: Popups,
    tick: Option<Task<()>>,
    _follows: [Subscription; 2],
}

impl PopupHost for VoiceDock {
    fn popups(&mut self) -> &mut Popups {
        &mut self.popups
    }
}

impl VoiceDock {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        let follows = [
            cx.observe_in(&session, window, |dock, _, window, cx| {
                dock.follow(window, cx);
                cx.notify();
            }),
            observe_prefs(cx),
        ];
        let mut dock = Self {
            session,
            since: None,
            popups: Popups::default(),
            tick: None,
            _follows: follows,
        };
        dock.follow(window, cx);
        dock
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        time_call(&mut self.since, &self.session.read(cx).state().voice);
        if self.since.is_none() {
            self.tick = None;
            return;
        }
        if self.tick.is_some() {
            return;
        }
        self.tick = Some(cx.spawn_in(window, async move |dock, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let ticked = dock.update_in(cx, |_, window, cx| {
                    if window.is_window_active() {
                        cx.notify();
                    }
                });
                if ticked.is_err() {
                    break;
                }
            }
        }));
    }
}
