use std::{cell::Cell, rc::Rc};

use gpui::{Context, Entity, Pixels, Point, Window};
use selixyyap_chat::ChatEvent;
use selixyyap_core::application::{Action, AppState, Pins};
use selixyyap_gpui_session::Session;

use crate::{
    found::common::Feed,
    overlay::Hold,
};

pub struct Pinned {
    pub(super) session: Entity<Session>,
    pub(super) feed: Feed,
    pub(super) hold: Hold,
    pub(super) anchor: Point<Pixels>,
    pub(super) top: Pixels,
    corner: Rc<Cell<Point<Pixels>>>,
    open: bool,
    room: Option<String>,
}

pub(super) fn listed(state: &AppState) -> Option<&Pins> {
    let large = state.profile.as_ref().is_some_and(|view| view.large);
    state
        .pins
        .as_ref()
        .filter(|pins| !large && state.selected.as_ref() == Some(&pins.room))
}

impl Pinned {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        cx.observe_in(&session, window, Self::sync).detach();
        cx.subscribe(&session, Self::heard).detach();
        Self {
            session,
            feed: Feed::default(),
            hold: Hold::new(cx),
            anchor: Point::default(),
            top: Pixels::ZERO,
            corner: Rc::default(),
            open: false,
            room: None,
        }
    }

    pub fn set_place(&mut self, top: Pixels, corner: Rc<Cell<Point<Pixels>>>) {
        self.top = top;
        self.corner = corner;
    }

    fn sync(&mut self, session: Entity<Session>, window: &mut Window, cx: &mut Context<'_, Self>) {
        let state = session.read(cx).state();
        let room = state.pins.as_ref().map(|pins| pins.room.as_str());
        if room != self.room.as_deref() {
            self.anchor = self.corner.get();
            self.room = room.map(str::to_owned);
        }
        let pins = listed(state);
        let open = pins.is_some();
        if !open && !self.open {
            return;
        }
        let messages = pins.and_then(|pins| pins.messages.as_ref()?.as_ref().ok());
        match messages {
            Some(messages) => {
                self.feed
                    .follow(messages.iter().map(|message| (message, None)));
            }
            None => self.feed.clear(),
        }
        if open && !self.open {
            self.hold.take(window, cx);
        } else if !open {
            self.hold.release(window);
        }
        self.open = open;
        cx.notify();
    }

    fn heard(&mut self, session: Entity<Session>, event: &ChatEvent, cx: &mut Context<'_, Self>) {
        if *event == ChatEvent::Pins {
            session.update(cx, |session, cx| {
                session.dispatch(Action::ShowPins(true), cx);
            });
        }
    }
}
