use selixyyap_nav::{Marks, home_marks};
use std::collections::BTreeSet;

use gpui::{Context, Entity, FocusHandle, Window};
use selixyyap_gpui_session::Session;

use crate::{
    common::{Opened, Rows},
    rail::model::{Row, rail_rows},
};

pub struct Rail {
    pub(super) session: Entity<Session>,
    pub(super) home: Marks,
    pub(super) rows: Rows<Row>,
    pub(super) open_folders: BTreeSet<String>,
    pub(super) menu: Option<Opened>,
    pub(super) focus: FocusHandle,
    pub(super) hovered: Option<String>,
}

impl Rail {
    pub fn new(session: Entity<Session>, _window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        cx.observe(&session, |rail, _, cx| {
            rail.refresh(cx);
            cx.notify();
        })
        .detach();
        let mut rail = Self {
            session,
            home: Marks::default(),
            rows: Rows::new(),
            open_folders: BTreeSet::new(),
            menu: None,
            focus: cx.focus_handle(),
            hovered: None,
        };
        rail.refresh(cx);
        rail
    }

    pub(super) fn refresh(&mut self, cx: &mut Context<'_, Self>) {
        let state = self.session.read(cx).state();
        self.home = home_marks(state);
        let rows = rail_rows(state, &self.open_folders);
        self.rows.replace(rows, Row::same_slot);
    }

    pub(crate) fn menu_open(&self) -> bool {
        self.menu.is_some()
    }
}
