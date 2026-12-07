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
    pub(super) pane: Option<Pane>,
    pub(super) unfolded: Vec<usize>,
    pub(super) status: StatusMenu,
    shown: Option<Shown>,
    wanted: Option<Pane>,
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
            pane: None,
            unfolded: Vec::new(),
            status: StatusMenu::default(),
            shown: None,
            wanted: None,
        }
    }

    pub(super) fn choose(&mut self, pane: Pane, cx: &mut Context<'_, Self>) {
        self.pane = Some(pane);
        let tab = match pane {
            Pane::Board => Some(ProfileTab::Board),
            Pane::Activity => Some(ProfileTab::Activity),
            Pane::Wishlist => Some(ProfileTab::Wishlist),
            Pane::Friends | Pane::Servers => None,
        };
        if let Some(tab) = tab {
            self.session.update(cx, |session, cx| {
                session.dispatch(Action::OpenProfileTab(tab), cx);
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
            self.pane = self.wanted.take();
            self.unfolded.clear();
        }
        if shown.is_none() {
            self.status.open = None;
            self.hold.release(window);
        } else if shown != self.shown {
            self.hold.take(window, cx);
        }
        self.shown = shown;
        Self::open_first_tab(&session, cx);
        cx.notify();
    }

    fn open_first_tab(session: &Entity<Session>, cx: &mut Context<'_, Self>) {
        let view = session.read(cx).state().profile.as_ref();
        let Some(view) = view.filter(|view| view.large && !view.loading) else {
            return;
        };
        let boarded = view
            .profile
            .widgets
            .iter()
            .any(|widget| !widget.games.is_empty());
        let tab = match boarded {
            true if !view.board_open => ProfileTab::Board,
            false if !view.activity_open => ProfileTab::Activity,
            _ => return,
        };
        session.update(cx, |session, cx| {
            session.dispatch(Action::OpenProfileTab(tab), cx);
        });
    }

    fn heard(&mut self, session: Entity<Session>, event: &ChatEvent, cx: &mut Context<'_, Self>) {
        let open = self.shown.as_ref().map(|shown| shown.user.as_str());
        let action = match event {
            ChatEvent::Person(user) => Action::ShowProfile {
                user: user.clone(),
                large: false,
            },
            ChatEvent::Mutual { user, friends } => {
                let pane = if *friends {
                    Pane::Friends
                } else {
                    Pane::Servers
                };
                if open == Some(user.as_str()) {
                    self.pane = Some(pane);
                    cx.notify();
                    Action::EnlargeProfile
                } else {
                    self.wanted = Some(pane);
                    Action::ShowProfile {
                        user: user.clone(),
                        large: true,
                    }
                }
            }
            _ => return,
        };
        session.update(cx, |session, cx| session.dispatch(action, cx));
    }
}
