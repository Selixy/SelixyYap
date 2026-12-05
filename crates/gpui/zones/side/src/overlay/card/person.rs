use gpui::{Context, Entity, Pixels, Point, Window};
use selixyyap_chat::ChatEvent;
use selixyyap_core::application::{Action, ProfileTab};
use selixyyap_gpui_session::Session;

use super::{face::StatusMenu, tabs::Pane};
use crate::{overlay::Hold, people::profile::ProfilePanel};

#[derive(Clone, PartialEq, Eq)]
struct Shown {
    user: String,
    large: bool,
}

pub struct PersonCard {
    pub(super) session: Entity<Session>,
    pub(super) sheet: ProfilePanel,
    pub(super) hold: Hold,
    pub(super) anchor: Point<Pixels>,
    pub(super) pane: Pane,
    pub(super) status: StatusMenu,
    shown: Option<Shown>,
}

impl PersonCard {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        cx.observe_in(&session, window, Self::sync).detach();
        cx.subscribe(&session, Self::heard).detach();
        Self {
            session,
            sheet: ProfilePanel::default(),
            hold: Hold::new(cx),
            anchor: Point::default(),
            pane: Pane::default(),
            status: StatusMenu::default(),
            shown: None,
        }
    }

    pub(super) fn choose(&mut self, pane: Pane, cx: &mut Context<'_, Self>) {
        self.pane = pane;
        let tab = match pane {
            Pane::Activity => Some(ProfileTab::Activity),
            Pane::Wishlist => Some(ProfileTab::Wishlist),
            Pane::Friends | Pane::Servers => None,
        };
        if let Some(tab) = tab {
            self.session.update(cx, |session, cx| {
                session.dispatch(Action::OpenProfileTab(tab), cx)
            });
        }
        cx.notify();
    }

    fn sync(&mut self, session: Entity<Session>, window: &mut Window, cx: &mut Context<'_, Self>) {
        let view = session.read(cx).state().profile.as_ref();
        let shown = view.map(|view| Shown {
            user: view.profile.id.clone(),
            large: view.large,
        });
        if shown.is_none() && self.shown.is_none() {
            return;
        }
        let user = |shown: &Option<Shown>| shown.as_ref().map(|shown| shown.user.clone());
        if user(&shown) != user(&self.shown) {
            self.anchor = window.mouse_position();
        }
        if shown.is_none() {
            self.status.open = None;
            self.hold.release(window);
        } else if shown != self.shown {
            self.hold.take(window, cx);
        }
        self.shown = shown;
        cx.notify();
    }

    fn heard(&mut self, session: Entity<Session>, event: &ChatEvent, cx: &mut Context<'_, Self>) {
        if let ChatEvent::Person(user) = event {
            let action = Action::ShowProfile {
                user: user.clone(),
                large: false,
            };
            session.update(cx, |session, cx| session.dispatch(action, cx));
        }
    }
}
