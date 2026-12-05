use gpui::{Context, Entity, UniformListScrollHandle, Window};
use selixyyap_core::application::Action;
use selixyyap_gpui_session::Session;

use crate::people::{members::roster::Roster, profile::ProfilePanel};

pub struct Members {
    pub(super) session: Entity<Session>,
    pub(super) roster: Roster,
    pub(super) profile: ProfilePanel,
    pub(super) scroll: UniformListScrollHandle,
    pub(super) hidden: bool,
}

impl Members {
    pub fn new(session: Entity<Session>, _window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        if !session.read(cx).state().profile_panel {
            session.update(cx, |session, cx| {
                session.dispatch(Action::ShowProfilePanel(true), cx);
            });
        }
        Self {
            session,
            roster: Roster::default(),
            profile: ProfilePanel::default(),
            scroll: UniformListScrollHandle::new(),
            hidden: false,
        }
    }

    pub fn hidden(&self) -> bool {
        self.hidden
    }

    pub fn set_hidden(&mut self, hidden: bool, cx: &mut Context<'_, Self>) {
        self.hidden = hidden;
        cx.notify();
    }
}
