use std::{cell::OnceCell, collections::HashSet, rc::Rc};

use gpui::Context;
use selixyyap_chat::{Pictures, Places};
use selixyyap_client::client::Client;
use selixyyap_core::application::{Action, AppState, Application};
use selixyyap_layout::Layout;

use super::backend::Link;
use super::messages::TipTimers;
use crate::preferences::restore;

pub struct Session {
    pub(super) client: Client,
    pub(super) pictures: Pictures,
    pub(super) revealed: Rc<HashSet<(String, usize)>>,
    pub(super) places: OnceCell<Places>,
    pub(crate) layout: Layout,
    pub(super) link: Link,
    pub(super) tips: TipTimers,
}

fn connects(action: &Action) -> bool {
    matches!(
        action,
        Action::Restore
            | Action::LinkDiscord
            | Action::LinkDiscordToken(_)
            | Action::SignInDiscord { .. }
    )
}

impl Session {
    pub fn new(mut client: Client, cx: &mut Context<'_, Self>) -> Self {
        let layout = restore(&mut client);
        let link = Link::new(client.state().preview);
        let mut session = Self {
            layout,
            client,
            pictures: Pictures::default(),
            revealed: Rc::default(),
            places: OnceCell::new(),
            link,
            tips: TipTimers::default(),
        };
        session.follow(cx);
        session
    }

    pub fn state(&self) -> &AppState {
        self.client.state()
    }

    pub fn app(&self) -> &Application {
        &self.client.app
    }

    pub fn dispatch(&mut self, action: Action, cx: &mut Context<'_, Self>) {
        if self.offline() && connects(&action) {
            return;
        }
        self.client.dispatch(action);
        self.follow(cx);
    }
}
