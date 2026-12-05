use gpui::{Context, Entity, Pixels, ScrollHandle, Size, Subscription, Task, Window};
use selixyyap_call::Focus;
use selixyyap_gpui_session::Session;

use crate::{
    common::observe_prefs,
    panels::{PopupHost, Popups},
    video::{Screens, install_buffers},
};

pub struct CallStage {
    pub(in crate::screen::stage) session: Entity<Session>,
    pub(in crate::screen::stage) screens: Screens,
    pub(in crate::screen::stage) focus: Option<Focus>,
    pub(super) watched: Option<String>,
    pub(in crate::screen::stage) area: Size<Pixels>,
    pub(in crate::screen::stage) scroll: ScrollHandle,
    pub(in crate::screen::stage) popups: Popups,
    _frames: Task<()>,
    _follows: [Subscription; 2],
}

impl PopupHost for CallStage {
    fn popups(&mut self) -> &mut Popups {
        &mut self.popups
    }
}

impl CallStage {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        install_buffers();
        let follows = [
            cx.observe(&session, |stage, _, cx| {
                stage.follow(cx);
                cx.notify();
            }),
            observe_prefs(cx),
        ];
        let mut stage = Self {
            session,
            screens: Screens::default(),
            focus: None,
            watched: None,
            area: Size::default(),
            scroll: ScrollHandle::new(),
            popups: Popups::default(),
            _frames: Self::frames(window, cx),
            _follows: follows,
        };
        stage.follow(cx);
        stage
    }
}
