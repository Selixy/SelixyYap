use gpui::{Context, Pixels, Point, point, px};
use selixyyap_gpui_kit::metrics;

use super::Sidebar;
use crate::common::Opened;

impl Sidebar {
    pub(crate) fn open_menu(&mut self, place: &str, at: Point<Pixels>, cx: &mut Context<'_, Self>) {
        self.open(place, at, false, cx);
    }

    pub(crate) fn open_header_menu(&mut self, place: &str, cx: &mut Context<'_, Self>) {
        let bar = self.header_bounds.get();
        let inset = (bar.size.width - px(metrics::SERVER_HEADER_MENU_WIDTH)) / 2.;
        let at = point(bar.left() + inset, bar.bottom() + px(metrics::SPACE_XXS));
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
