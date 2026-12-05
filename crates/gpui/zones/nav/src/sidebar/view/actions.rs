use gpui::{Context, Pixels, Point};

use super::Sidebar;
use crate::common::Opened;

impl Sidebar {
    pub(crate) fn toggle_category(&mut self, fold: &str, cx: &mut Context<'_, Self>) {
        let Some(server) = self.server.clone() else {
            return;
        };
        let folded = self.collapsed.entry(server).or_default();
        if !folded.remove(fold) {
            folded.insert(fold.to_owned());
        }
        self.refresh(cx);
        cx.notify();
    }

    pub(crate) fn open_menu(&mut self, place: &str, at: Point<Pixels>, cx: &mut Context<'_, Self>) {
        self.open(place, at, false, cx);
    }

    pub(crate) fn open_header_menu(
        &mut self,
        place: &str,
        at: Point<Pixels>,
        cx: &mut Context<'_, Self>,
    ) {
        self.open(place, at, true, cx);
    }

    pub(crate) fn open_events(&mut self, at: Point<Pixels>, cx: &mut Context<'_, Self>) {
        let Some(server) = self.server.clone() else {
            return;
        };
        self.menu = Some(Opened {
            place: server,
            at,
            header: false,
            events: true,
        });
        cx.notify();
    }

    fn open(&mut self, place: &str, at: Point<Pixels>, header: bool, cx: &mut Context<'_, Self>) {
        self.menu = Some(Opened {
            place: place.to_owned(),
            at,
            header,
            events: false,
        });
        cx.notify();
    }

    pub(super) fn close_menu(&mut self, cx: &mut Context<'_, Self>) {
        self.menu = None;
        cx.notify();
    }
}
