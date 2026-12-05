use std::{
    hash::{DefaultHasher, Hash, Hasher},
    rc::Rc,
};

use gpui::{Context, Entity, ListAlignment, ListState, Pixels, Point, Window, px};
use selixyyap_chat::{Pictures, Surface};
use selixyyap_core::{application::Action, clock, i18n::tr};
use selixyyap_gpui_kit::TextInputEvent;
use selixyyap_gpui_session::Session;
use selixyyap_side::{Card, forum_cards, forum_note};

use crate::threads::common::{Query, near_end, refill};

const OVERDRAW: f32 = 400.0;
const MINUTE_MS: u64 = 60_000;

pub struct Forum {
    pub(super) session: Entity<Session>,
    pub(super) pictures: Pictures,
    pub(super) query: Query,
    pub(super) list: ListState,
    pub(super) cards: Rc<Vec<Card>>,
    pub(super) note: Option<String>,
    pub(super) empty: bool,
    pub(super) searched: bool,
    pub(super) by_creation: bool,
    pub(super) menu: Option<Point<Pixels>>,
    room: Option<String>,
    shown: u64,
}

fn more(session: &Entity<Session>, list: &ListState) {
    let target = session.clone();
    list.set_scroll_handler(move |event, _, cx| {
        if !near_end(event) {
            return;
        }
        let wants = target.read(cx).state().forum().is_some_and(|forum| {
            let posts = target.read(cx).app().forum_posts().unwrap_or_default();
            forum.wants_more(posts.active.len() + posts.older.len()) && !forum.loading()
        });
        if wants {
            target.update(cx, |session, cx| session.dispatch(Action::MorePosts, cx));
        }
    });
}

impl Forum {
    pub fn new(session: Entity<Session>, _window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        cx.observe(&session, Self::sync).detach();
        let query = Query::bare(tr("forum.search_posts"), cx);
        cx.subscribe(&query.input, |forum, _, event, cx| forum.typed(event, cx))
            .detach();
        let list = ListState::new(0, ListAlignment::Top, px(OVERDRAW));
        more(&session, &list);
        let mut forum = Self {
            pictures: Session::chat(&session, Surface::default(), cx).pictures,
            session: session.clone(),
            query,
            list,
            cards: Rc::default(),
            note: None,
            empty: false,
            searched: false,
            by_creation: false,
            menu: None,
            room: None,
            shown: 0,
        };
        forum.sync(session, cx);
        forum
    }

    fn sync(&mut self, session: Entity<Session>, cx: &mut Context<'_, Self>) {
        let app = session.read(cx).app();
        let Some(forum) = app.state.forum() else {
            if self.room.take().is_some() {
                self.cards = Rc::default();
                self.list.reset(0);
                self.query.reset(cx);
                self.menu = None;
                cx.notify();
            }
            return;
        };
        let room = forum.list.room.clone();
        let posts = app.forum_posts().unwrap_or_default();
        (self.note, self.empty) = forum_note(forum, &posts);
        self.searched = posts.found.is_some();
        let loading = forum.loading();
        let now = clock::now_ms();
        let mut hasher = DefaultHasher::new();
        (&posts, &room, now / MINUTE_MS).hash(&mut hasher);
        let shown = hasher.finish();
        let same = self.room.as_ref() == Some(&room);
        if !same || self.shown != shown {
            let info = app.forum_info(&room).unwrap_or_default();
            self.by_creation = info.by_creation;
            let twelve_hour = session.read(cx).twelve_hour();
            self.cards = Rc::new(forum_cards(&posts, &info, now, |at, now| {
                clock::sent(at / 1000, now / 1000, twelve_hour, false)
            }));
        }
        let rows = self.cards.len() + usize::from(loading);
        if !same || self.shown != shown || self.list.item_count() != rows {
            refill(&self.list, rows, same);
        }
        if !same {
            self.query.reset(cx);
        }
        self.shown = shown;
        self.room = Some(room);
        cx.notify();
    }

    fn typed(&mut self, event: &TextInputEvent, cx: &mut Context<'_, Self>) {
        if let Some(query) = self.query.heard(event, cx) {
            self.session.update(cx, |session, cx| {
                session.dispatch(Action::SearchPosts(query), cx);
            });
        }
    }
}
