use gpui::{Context, Pixels, Point};

use super::Rail;
use crate::common::Opened;

impl Rail {
    pub(crate) fn hovered_id(&self) -> Option<&str> {
        self.hovered.as_deref()
    }

    pub(crate) fn hover(&mut self, id: &str, over: bool, cx: &mut Context<'_, Self>) {
        let now = over.then(|| id.to_owned());
        if over || self.hovered.as_deref() == Some(id) {
            if self.hovered != now {
                self.hovered = now;
                cx.notify();
            }
        }
    }

    pub(crate) fn toggle_folder(&mut self, folder: &str, cx: &mut Context<'_, Self>) {
        if !self.open_folders.remove(folder) {
            self.open_folders.insert(folder.to_owned());
        }
        self.refresh(cx);
        cx.notify();
    }

    pub(crate) fn open_menu(&mut self, place: &str, at: Point<Pixels>, cx: &mut Context<'_, Self>) {
        self.menu = Some(Opened {
            place: place.to_owned(),
            at,
            header: false,
            events: false,
        });
        cx.notify();
    }

    pub(super) fn close_menu(&mut self, cx: &mut Context<'_, Self>) {
        self.menu = None;
        cx.notify();
    }
}
