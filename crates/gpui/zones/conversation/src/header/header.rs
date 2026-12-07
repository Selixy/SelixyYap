use std::{cell::Cell, rc::Rc, sync::Arc};

use gpui::{AppContext, Context, Entity, EventEmitter, Pixels, Point};
use selixyyap_chat::{ChatContext, Surface};
use selixyyap_core::{
    application::Action,
    i18n::{self, tr},
};
use selixyyap_gpui_kit::{TextInput, TextInputEvent};
use selixyyap_gpui_session::Session;
use selixyyap_markdown::Body;

use super::{
    HeaderAnchors,
    facts::{Facts, topic_body},
};
use crate::{ConversationEvent, conversation::common::Paint};

pub(crate) struct Header {
    pub(super) session: Entity<Session>,
    pub(super) facts: Option<Facts>,
    pub(super) topic: Option<Arc<Body>>,
    pub(super) search: Entity<TextInput>,
    pub(super) context: ChatContext,
    pub(super) members_shown: bool,
    pub(super) bell: Rc<Cell<Point<Pixels>>>,
    pub(super) anchors: HeaderAnchors,
    paint: Paint,
}

impl EventEmitter<ConversationEvent> for Header {}

impl Header {
    pub(crate) fn new(
        session: Entity<Session>,
        anchors: HeaderAnchors,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        let search = cx.new(|cx| TextInput::new(cx).bare());
        cx.observe(&session, Self::sync).detach();
        cx.subscribe(&search, Self::typed).detach();
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
        let members_shown = !session.read(cx).members_hidden();
        let mut header = Self {
            context: Session::chat(&session, Surface::Timeline, cx),
            session: session.clone(),
            facts: None,
            topic: None,
            search,
            members_shown,
            bell: Rc::default(),
            anchors,
            paint: Paint::default(),
        };
        header.sync(session, cx);
        header
    }

    fn sync(&mut self, session: Entity<Session>, cx: &mut Context<'_, Self>) {
        let state = session.read(cx).state();
        let facts = Facts::of(state);
        let paint = Paint::of(state, &self.context.pictures);
        if facts == self.facts && paint == self.paint {
            return;
        }
        let topic = facts.as_ref().and_then(|facts| facts.topic.as_ref());
        if topic != self.facts.as_ref().and_then(|facts| facts.topic.as_ref()) {
            self.topic = topic.map(|topic| topic_body(topic));
        }
        if !paint.same_places(&self.paint) {
            self.context = Session::chat(&session, Surface::Timeline, cx);
        }
        let room = |facts: &Option<Facts>| facts.as_ref().map(|facts| facts.room.clone());
        let switched = room(&facts) != room(&self.facts);
        let searched = |facts: &Option<Facts>| facts.as_ref()?.search.clone();
        let place = searched(&facts)
            .filter(|place| switched || searched(&self.facts).as_ref() != Some(place));
        self.search.update(cx, |search, cx| {
            if switched {
                search.clear(cx);
            }
            if let Some(place) = place {
                search.set_placeholder(i18n::fill(tr("header.search"), &[&place]), cx);
            }
        });
        self.facts = facts;
        self.paint = paint;
        cx.notify();
    }

    fn typed(
        &mut self,
        search: Entity<TextInput>,
        event: &TextInputEvent,
        cx: &mut Context<'_, Self>,
    ) {
        let query = match event {
            TextInputEvent::Submitted => search.read(cx).text().to_owned(),
            TextInputEvent::Cancelled => {
                search.update(cx, |search, cx| search.clear(cx));
                String::new()
            }
            TextInputEvent::Changed if search.read(cx).text().is_empty() => String::new(),
            TextInputEvent::Changed => return,
        };
        self.session.update(cx, |session, cx| {
            session.dispatch(Action::Search(query), cx);
        });
    }

    pub(super) fn clear_search(&mut self, cx: &mut Context<'_, Self>) {
        self.search.update(cx, |search, cx| search.clear(cx));
        self.session.update(cx, |session, cx| {
            session.dispatch(Action::Search(String::new()), cx);
        });
    }

    pub(super) fn toggle_members(&mut self, cx: &mut Context<'_, Self>) {
        self.members_shown = !self.members_shown;
        cx.emit(ConversationEvent::Members(self.members_shown));
        cx.notify();
    }
}
