use gpui::{Context, Entity, FocusHandle, ListAlignment, ListState, SharedString, Window, px};
use selixyyap_core::{
    application::{AppState, Search},
    discord::{parse_room, parse_server, server_id},
    i18n::{self, tr},
};
use selixyyap_gpui_session::Session;

use super::commands::load_on_scroll;
use crate::found::common::{Feed, Heading};

const OVERDRAW: f32 = 400.;

pub struct Results {
    pub(super) session: Entity<Session>,
    pub(super) feed: Feed,
    pub(super) list: ListState,
    pub(super) focus: FocusHandle,
    query: Option<(String, String)>,
}

fn server_name(state: &AppState, room: &str) -> Option<SharedString> {
    let (guild, _) = parse_room(room)?;
    let id = server_id(guild);
    state
        .servers
        .iter()
        .find(|server| server.id == id)
        .map(|server| server.name.clone().into())
}

fn headings(state: &AppState, search: &Search) -> Vec<Option<Heading>> {
    let server = parse_server(&search.place).is_some();
    let mut previous = None;
    search
        .results
        .iter()
        .map(|hit| {
            let starts = previous.replace(&hit.room) != Some(&hit.room);
            let rooms = (server && starts).then(|| state.rooms.iter());
            let room = rooms?.find(|room| room.id == hit.room)?;
            Some(Heading {
                room: room.name.clone().into(),
                server: server_name(state, &hit.room),
            })
        })
        .collect()
}

pub(super) fn title(search: &Search) -> String {
    if search.results.is_empty() && search.loading {
        tr("common.searching").to_owned()
    } else if search.results.is_empty() && search.error.is_some() {
        tr("common.search").to_owned()
    } else {
        i18n::trn("{n} Result", "{n} Results", search.total as usize)
    }
}

impl Results {
    pub fn new(session: Entity<Session>, _window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        cx.observe(&session, Self::sync).detach();
        let list = ListState::new(0, ListAlignment::Top, px(OVERDRAW));
        load_on_scroll(&session, &list);
        let mut results = Self {
            session: session.clone(),
            feed: Feed::default(),
            list,
            focus: cx.focus_handle(),
            query: None,
        };
        results.sync(session, cx);
        results
    }

    fn sync(&mut self, session: Entity<Session>, cx: &mut Context<'_, Self>) {
        let state = session.read(cx).state();
        let Some(search) = state.search_shown() else {
            if self.query.take().is_some() {
                self.feed.clear();
                self.list.reset(0);
                cx.notify();
            }
            return;
        };
        let query = Some((search.place.clone(), search.query.clone()));
        if query != self.query {
            self.query = query;
            self.feed.clear();
            self.list.reset(0);
        }
        let messages = search.results.iter().map(|hit| &hit.message);
        let found = messages.zip(headings(state, search));
        let found: Vec<_> = found.collect();
        if let Some(change) = self.feed.follow(found.into_iter()) {
            self.list
                .splice(change.kept..change.before, change.after - change.kept);
        }
        cx.notify();
    }
}
