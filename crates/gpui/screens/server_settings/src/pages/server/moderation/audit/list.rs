use std::cell::Cell;

use gpui::{ListAlignment, ListState, px};
use selixyyap_core::application::{Action, AuditInput, AuditLogPage, SettingsPage};

use crate::common::Env;

const OVERDRAW: f32 = 400.0;
const NEAR: usize = 3;

pub(crate) struct AuditList {
    pub(super) state: ListState,
    seen: Cell<(usize, Option<usize>, u64)>,
    wired: Cell<bool>,
}

impl Default for AuditList {
    fn default() -> Self {
        Self {
            state: ListState::new(0, ListAlignment::Top, px(OVERDRAW)),
            seen: Cell::new((0, None, 0)),
            wired: Cell::new(false),
        }
    }
}

fn wants_more(app: &selixyyap_core::application::Application) -> bool {
    match app
        .state
        .server_settings
        .as_ref()
        .and_then(|core| core.page.as_ref())
    {
        Some(SettingsPage::AuditLog(page)) => page.older && !page.fetching(),
        _ => false,
    }
}

impl AuditList {
    pub fn sync(&self, env: &Env, page: &AuditLogPage, count: usize) {
        let first = page.rows.first().map_or(0, |row| row.id);
        let now = (count, page.open, first);
        let before = self.seen.replace(now);
        if before != now {
            let top = self.state.logical_scroll_top();
            self.state.reset(count);
            if before.2 == first && before.0 <= count {
                self.state.scroll_to(top);
            }
        }
        if !self.wired.replace(true) {
            let session = env.session().clone();
            self.state.set_scroll_handler(move |event, _, cx| {
                let near = event.visible_range.end + NEAR >= event.count;
                if near && wants_more(session.read(cx).app()) {
                    session.update(cx, |session, cx| {
                        session.dispatch(Action::AuditLog(AuditInput::More), cx);
                    });
                }
            });
        }
    }
}
