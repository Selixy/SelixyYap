use std::collections::HashSet;

use gpui::{
    AppContext, Context, Corner, Entity, EventEmitter, FocusHandle, Pixels, Point, ScrollHandle,
    Window,
};
use selixyyap_core::application::Action;
use selixyyap_gpui_kit::{Icon, TextInput};
use selixyyap_gpui_session::Session;

use super::Board;
use crate::conversation::overlay::picker::pictures::Shelf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PickerTab {
    Emoji,
    Gifs,
    Stickers,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    Composer,
    Editor,
    React(String),
}

#[derive(Clone, Debug)]
pub(crate) struct Request {
    pub target: Target,
    pub tab: PickerTab,
    pub position: Point<Pixels>,
    pub anchor: Corner,
}

pub(in crate::conversation::overlay::picker) struct Open {
    pub request: Request,
    pub tabs: bool,
    pub room: Option<String>,
    pub back: Option<FocusHandle>,
}

#[derive(Clone, Debug)]
pub(crate) struct Insert {
    pub text: String,
    pub editor: bool,
}

pub(crate) struct Picker {
    pub(in crate::conversation::overlay::picker) session: Entity<Session>,
    pub(in crate::conversation::overlay::picker) search: Entity<TextInput>,
    pub(in crate::conversation::overlay::picker) open: Option<Open>,
    pub(in crate::conversation::overlay::picker) board: Board,
    pub(in crate::conversation::overlay::picker) scroll: ScrollHandle,
    pub(in crate::conversation::overlay::picker) rail: ScrollHandle,
    pub(in crate::conversation::overlay::picker) shelf: Shelf,
    pub(in crate::conversation::overlay::picker) hover: Option<usize>,
    pub(in crate::conversation::overlay::picker) dismissed: Option<(PickerTab, Point<Pixels>)>,
    pub(in crate::conversation::overlay::picker) typed: u64,
    pub(in crate::conversation::overlay::picker) folded: HashSet<String>,
}

impl EventEmitter<Insert> for Picker {}

impl Picker {
    pub(crate) fn new(
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        let search = cx.new(|cx| TextInput::new(cx).leading(Icon::Search));
        cx.subscribe_in(&search, window, Self::typed).detach();
        cx.observe_in(&session, window, Self::follow).detach();
        Self {
            session,
            search,
            open: None,
            board: Board::default(),
            scroll: ScrollHandle::new(),
            rail: ScrollHandle::new(),
            shelf: Shelf::default(),
            hover: None,
            dismissed: None,
            typed: 0,
            folded: HashSet::new(),
        }
    }

    fn follow(
        &mut self,
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(open) = &self.open else {
            return;
        };
        let state = session.read(cx).state();
        let gone = open.room != state.selected
            || matches!(&open.request.target, Target::React(item) if state.message(item).is_none());
        if gone {
            self.close(window, cx);
        } else {
            self.board.stale();
            cx.notify();
        }
    }

    pub(in crate::conversation::overlay::picker) fn send(
        &self,
        action: Action,
        cx: &mut Context<'_, Self>,
    ) {
        self.session
            .update(cx, |session, cx| session.dispatch(action, cx));
    }
}
