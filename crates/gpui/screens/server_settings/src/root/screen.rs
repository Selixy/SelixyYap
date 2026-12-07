use std::collections::BTreeSet;

use gpui::{Context, Entity, FocusHandle, Pixels, Point, ScrollHandle, Task, Window};
use selixyyap_chat::Pictures;
use selixyyap_core::chat::ServerPicture;
use selixyyap_gpui_session::Session;

use crate::{
    common::{Dropdown, Fields},
    pages::{AuditList, SafetyScale},
};

#[derive(Default)]
pub(crate) struct Local {
    pub menu: Option<Dropdown>,
    pub nudge: u32,
    pub warned: Option<Task<()>>,
    pub hex: Option<(String, String)>,
    pub colour_at: Option<Point<Pixels>>,
    pub emoji: String,
    pub settle: Option<Task<()>>,
    pub renaming: Option<(String, String)>,
    pub picked: Pictures,
    pub audit: AuditList,
    pub scale: Option<SafetyScale>,
    pub checked: BTreeSet<String>,
    pub perks: Option<ServerPicture>,
    pub learn: bool,
    pub learn_scroll: ScrollHandle,
    pub learn_question: Option<usize>,
    pub checkout: Option<usize>,
}

pub struct ServerSettings {
    pub(crate) session: Entity<Session>,
    pub(crate) fields: Fields,
    pub(crate) local: Local,
    pub(super) focus: FocusHandle,
    pub(super) before: Option<FocusHandle>,
    pub(super) shown: Option<String>,
}

impl ServerSettings {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        cx.observe_in(&session, window, |screen, _, window, cx| {
            screen.follow(window, cx);
        })
        .detach();
        let mut screen = Self {
            session,
            fields: Fields::default(),
            local: Local::default(),
            focus: cx.focus_handle(),
            before: None,
            shown: None,
        };
        screen.follow(window, cx);
        screen
    }
}
