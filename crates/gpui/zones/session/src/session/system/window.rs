use std::path::Path;

use gpui::Context;
use selixyyap_core::runtime::BackgroundRuntime;
use selixyyap_desktop_policy::{keep_placement, toggle_voice_mode};

use crate::session::Session;

impl Session {
    pub fn root(&self) -> &Path {
        self.client.root()
    }

    pub fn runtime(&self) -> &BackgroundRuntime {
        self.client.runtime()
    }

    pub fn focused(&self) -> bool {
        self.link.focused
    }

    pub fn toggle_voice_mode(&mut self, cx: &mut Context<'_, Self>) {
        toggle_voice_mode(&mut self.layout, self.client.root());
        cx.notify();
    }

    pub fn keep_placement(
        &mut self,
        size: (f32, f32),
        position: Option<[i32; 2]>,
        maximized: bool,
    ) {
        if !self.offline() {
            let root = self.client.root();
            keep_placement(&mut self.layout, root, size, position, maximized);
        }
    }
}
