use std::{cell::OnceCell, collections::HashSet, rc::Rc};

use gpui::{AppContext, Context, Entity};
use selixyyap_chat::{Picks, Pictures, Places, Starred};
use selixyyap_client::client::Client;
use selixyyap_core::application::{Action, AppState, Application};
use selixyyap_layout::Layout;
use selixyyap_plugins::Offers;

use super::SharedWords;
use crate::{
    preferences::restore,
    session::{backend::Link, messages::TipTimers},
};

pub struct Session {
    pub(in crate::session) client: Client,
    pub(in crate::session) pictures: Pictures,
    pub(in crate::session) revealed: Rc<HashSet<(String, usize)>>,
    pub(in crate::session) picks: Picks,
    pub(in crate::session) places: OnceCell<Places>,
    pub(in crate::session) starred: OnceCell<Starred>,
    pub(crate) layout: Layout,
    pub(in crate::session) link: Link,
    pub(in crate::session) tips: TipTimers,
    pub(super) words: SharedWords,
    pub(super) offers: Entity<Offers>,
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
        let offers = Offers::read(&layout.prefs.plugins);
        let words = SharedWords::new(client.root(), offers.clone());
        let offers = cx.new(|_| offers);
        let mut session = Self {
            layout,
            client,
            pictures: Pictures::default(),
            revealed: Rc::default(),
            picks: Picks::default(),
            places: OnceCell::new(),
            starred: OnceCell::new(),
            link,
            tips: TipTimers::default(),
            words,
            offers,
        };
        session.follow(cx);
        session.load_plugin_emojis(cx);
        session.watch_animations(cx);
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
        self.learn_sent(&action, cx);
        self.client.dispatch(action);
        self.follow(cx);
    }
}
