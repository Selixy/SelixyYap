use std::path::PathBuf;

use gpui::Context;
use selixyyap_core::{application::Action, chat::Refusal};
use selixyyap_desktop_policy::{drop_files, takes_files};

use crate::session::Session;

impl Session {
    pub fn takes_files(&self, aside: bool) -> bool {
        takes_files(self.state(), aside)
    }

    pub fn paste_files(&mut self, aside: bool, paths: Vec<PathBuf>, cx: &mut Context<'_, Self>) {
        let action = if aside {
            Action::StageAside(paths)
        } else {
            Action::Stage(paths)
        };
        self.dispatch(action, cx);
    }

    pub fn drop_files(
        &mut self,
        aside: bool,
        paths: Vec<PathBuf>,
        cx: &mut Context<'_, Self>,
    ) -> Option<Refusal> {
        if paths.is_empty() {
            return None;
        }
        match drop_files(self.state(), aside, paths) {
            Ok(action) => {
                self.dispatch(action, cx);
                None
            }
            Err(refusal) => Some(refusal),
        }
    }
}
