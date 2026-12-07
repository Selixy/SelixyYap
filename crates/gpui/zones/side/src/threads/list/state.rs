use std::{cell::Cell, rc::Rc};

use gpui::{Context, Entity, ListAlignment, ListState, Pixels, Point, SharedString, Window, px};
use selixyyap_core::{
    application::{Action, Application},
    chat::ListedThread,
    i18n::tr,
};
use selixyyap_gpui_kit::TextInputEvent;
use selixyyap_gpui_session::Session;
use selixyyap_side::{thread_headings, thread_note};

use crate::{
    overlay::Hold,
    threads::common::{Query, near_end, refill},
};

const OVERDRAW: f32 = 200.0;

#[derive(PartialEq)]
pub(super) struct Entry {
    pub heading: Option<SharedString>,
    pub thread: ListedThread,
}

pub struct Threads {
    pub(super) session: Entity<Session>,
    pub(super) hold: Hold,
    pub(super) anchor: Point<Pixels>,
    pub(super) top: Pixels,
    corner: Rc<Cell<Point<Pixels>>>,
    pub(super) room: Option<String>,
    pub(super) query: Query,
    pub(super) list: ListState,
    pub(super) entries: Rc<Vec<Entry>>,
    pub(super) note: Option<String>,
}

fn entries(app: &Application) -> Vec<Entry> {
    let found = app
        .state
        .thread_list()
        .and_then(|list| list.search.as_ref()?.found.as_ref()?.as_ref().ok());
    let plain = |thread: &ListedThread| Entry {
        heading: None,
        thread: thread.clone(),
    };
    if let Some(found) = found {
        return found.iter().map(plain).collect();
    }
    let sections = app.thread_sections().unwrap_or_default();
    let mut entries = Vec::new();
    for (threads, heading) in thread_headings(&sections) {
        let first = entries.len();
        entries.extend(threads.iter().map(plain));
        if let Some(entry) = entries.get_mut(first) {
            entry.heading = Some(heading.into());
        }
    }
    entries
}

impl Threads {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        cx.observe_in(&session, window, Self::sync).detach();
        let query = Query::new(tr("header_popovers.search_for_thread_name"), cx);
        cx.subscribe(&query.input, |threads, _, event, cx| {
            threads.typed(event, cx);
        })
        .detach();
        let list = ListState::new(0, ListAlignment::Top, px(OVERDRAW));
        let target = session.clone();
        list.set_scroll_handler(move |event, _, cx| {
            let wants = near_end(event)
                && target
                    .read(cx)
                    .state()
                    .thread_list()
                    .is_some_and(|list| list.more && !list.loading && list.search.is_none());
            if wants {
                target.update(cx, |session, cx| session.dispatch(Action::MoreThreads, cx));
            }
        });
        Self {
            session,
            hold: Hold::new(cx),
            anchor: Point::default(),
            top: Pixels::ZERO,
            corner: Rc::default(),
            room: None,
            query,
            list,
            entries: Rc::default(),
            note: None,
        }
    }

    pub fn set_place(&mut self, top: Pixels, corner: Rc<Cell<Point<Pixels>>>) {
        self.top = top;
        self.corner = corner;
    }

    fn sync(&mut self, session: Entity<Session>, window: &mut Window, cx: &mut Context<'_, Self>) {
        let app = session.read(cx).app();
        let Some(list) = app.state.thread_list() else {
            if self.room.take().is_some() {
                self.entries = Rc::default();
                self.list.reset(0);
                self.hold.release(window);
                cx.notify();
            }
            return;
        };
        let (room, next) = (list.room.clone(), entries(app));
        self.note = thread_note(list, next.is_empty());
        let rows = next.len() + usize::from(list.loading);
        let same = self.room.as_ref() == Some(&room);
        if !same || *self.entries != next || self.list.item_count() != rows {
            self.entries = Rc::new(next);
            refill(&self.list, rows, same);
        }
        if !same {
            self.anchor = self.corner.get();
            self.room = Some(room);
            self.query.reset(cx);
            self.hold.take(window, cx);
        }
        cx.notify();
    }

    fn typed(&mut self, event: &TextInputEvent, cx: &mut Context<'_, Self>) {
        if let Some(query) = self.query.heard(event, cx) {
            self.session.update(cx, |session, cx| {
                session.dispatch(Action::SearchThreads(query), cx);
            });
        }
    }
}
