use std::{
    cell::Cell,
    collections::{BTreeSet, HashMap},
    rc::Rc,
};

use gpui::{Bounds, Context, Entity, FocusHandle, Pixels, Window};
use selixyyap_core::application::Navigation;
use selixyyap_gpui_call::{PopupHost, Popups};
use selixyyap_gpui_session::Session;

use crate::{
    common::{Opened, Rows},
    resize::Width,
    sidebar::model::{Access, Line, direct_lines, server_lines},
};

pub struct Sidebar {
    pub(super) session: Entity<Session>,
    pub(super) rows: Rows<Line>,
    pub(super) server: Option<String>,
    pub(super) collapsed: HashMap<String, BTreeSet<String>>,
    pub(super) menu: Option<Opened>,
    pub(super) focus: FocusHandle,
    pub(super) popups: Popups,
    pub(super) header_bounds: Rc<Cell<Bounds<Pixels>>>,
}

impl PopupHost for Sidebar {
    fn popups(&mut self) -> &mut Popups {
        &mut self.popups
    }
}

impl Sidebar {
    pub(crate) fn server(&self) -> Option<&str> {
        self.server.as_deref()
    }

    pub fn new(session: Entity<Session>, _window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        let width = Width::shared(&session, cx);
        cx.observe(&width, |_, _, cx| cx.notify()).detach();
        cx.observe(&session, |sidebar, _, cx| {
            sidebar.refresh(cx);
            cx.notify();
        })
        .detach();
        let mut sidebar = Self {
            session,
            rows: Rows::new(),
            server: None,
            collapsed: HashMap::new(),
            menu: None,
            focus: cx.focus_handle(),
            popups: Popups::default(),
            header_bounds: Rc::default(),
        };
        sidebar.refresh(cx);
        sidebar
    }

    pub(super) fn refresh(&mut self, cx: &mut Context<'_, Self>) {
        let state = self.session.read(cx).state();
        let server = match &state.navigation {
            Navigation::DirectMessages => None,
            Navigation::Server(id) => Some(id.clone()),
        };
        let lines = match &server {
            None => direct_lines(state),
            Some(id) => {
                let access = Access::of(self.session.read(cx).app(), id);
                server_lines(state, id, &access, self.collapsed.get(id))
            }
        };
        if self.server != server {
            self.server = server;
            self.menu = None;
            self.rows.clear();
        }
        self.rows.replace(lines, Line::same_slot);
    }
}
