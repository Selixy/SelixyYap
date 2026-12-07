// The folders open on this device, and what a folder's menu closes.
use std::rc::Rc;

use gpui::{App, Context};

use super::Rail;
use crate::common::Folding;

impl Rail {
    pub(crate) fn toggle_folder(&mut self, folder: &str, cx: &mut Context<'_, Self>) {
        if !self.open_folders.remove(folder) {
            self.open_folders.insert(folder.to_owned());
        }
        self.refresh(cx);
        cx.notify();
    }

    fn close_all_folders(&mut self, cx: &mut Context<'_, Self>) {
        self.open_folders.clear();
        self.refresh(cx);
        cx.notify();
    }

    pub(super) fn folding(&self, place: &str, cx: &Context<'_, Self>) -> Option<Folding> {
        if !self.session.read(cx).state().is_folder(place) {
            return None;
        }
        let view = cx.entity();
        Some(Folding {
            folded: !self.open_folders.contains(place),
            all_folded: self.open_folders.is_empty(),
            toggle: None,
            fold_all: Rc::new(move |cx: &mut App| {
                view.update(cx, Rail::close_all_folders);
            }),
        })
    }
}
