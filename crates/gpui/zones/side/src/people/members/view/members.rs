use std::{rc::Rc, time::Duration};

use gpui::{Context, Entity, ListAlignment, ListState, Pixels, Point, Task, Window, px};
use selixyyap_core::application::Action;
use selixyyap_gpui_session::Session;

use crate::people::{
    members::{
        activity::{ActivityCard, GearCorner},
        roster::Roster,
    },
    profile::ProfilePanel,
};

const OVERDRAW: f32 = 200.0;
const TICK: Duration = Duration::from_secs(60);

#[derive(Clone, PartialEq, Eq)]
pub(super) enum ListSlot {
    ActivityHeader {
        count: usize,
        hidden: bool,
        expanded: bool,
    },
    ActivityCard(ActivityCard),
    Roster(usize),
}

pub struct Members {
    pub(super) session: Entity<Session>,
    pub(super) roster: Roster,
    pub(super) profile: ProfilePanel,
    pub(super) scroll: ListState,
    pub(super) slots: Rc<Vec<ListSlot>>,
    pub(super) activity_expanded: bool,
    pub(super) activity_tick: Option<Task<()>>,
    pub(super) activity_gear: GearCorner,
    pub(super) activity_menu: Option<Point<Pixels>>,
    pub(super) hidden: bool,
}

impl Members {
    pub fn new(session: Entity<Session>, _window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        if !session.read(cx).state().profile_panel {
            session.update(cx, |session, cx| {
                session.dispatch(Action::ShowProfilePanel(true), cx);
            });
        }
        Self {
            session,
            roster: Roster::default(),
            profile: ProfilePanel::default(),
            scroll: ListState::new(0, ListAlignment::Top, px(OVERDRAW)),
            slots: Rc::default(),
            activity_expanded: false,
            activity_tick: None,
            activity_gear: GearCorner::default(),
            activity_menu: None,
            hidden: false,
        }
    }

    pub fn hidden(&self) -> bool {
        self.hidden
    }

    pub fn set_hidden(&mut self, hidden: bool, cx: &mut Context<'_, Self>) {
        self.hidden = hidden;
        if hidden {
            self.activity_tick = None;
        }
        cx.notify();
    }

    pub(super) fn sync_tick(&mut self, active: bool, cx: &mut Context<'_, Self>) {
        if !active {
            self.activity_tick = None;
            return;
        }
        if self.activity_tick.is_some() {
            return;
        }
        self.activity_tick = Some(cx.spawn(async move |members, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                if members.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        }));
    }
}
