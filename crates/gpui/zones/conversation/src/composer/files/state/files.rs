use std::{collections::HashMap, path::PathBuf, sync::Arc};

use gpui::{Context, Entity, RenderImage, Window};
use selixyyap_core::chat::Staged;
use selixyyap_gpui_session::Session;

pub(in crate::composer) struct Files {
    pub(in crate::composer::files) session: Entity<Session>,
    pub(in crate::composer::files) staged: Vec<Staged>,
    pub(in crate::composer::files) spoilers: bool,
    pub(in crate::composer::files) previews: HashMap<PathBuf, Option<Arc<RenderImage>>>,
}

impl Files {
    pub(in crate::composer) fn new(
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        cx.observe_in(&session, window, Self::follow).detach();
        let mut files = Self {
            session: session.clone(),
            staged: Vec::new(),
            spoilers: false,
            previews: HashMap::new(),
        };
        files.follow(session, window, cx);
        files
    }

    fn follow(
        &mut self,
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let state = session.read(cx).state();
        let spoilers = state.can_mark_spoilers();
        if state.staged() == self.staged && spoilers == self.spoilers {
            return;
        }
        self.staged = state.staged().to_vec();
        self.spoilers = spoilers;
        self.forget(window, cx);
        self.prepare(cx);
        cx.notify();
    }
}
