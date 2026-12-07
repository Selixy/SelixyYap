use gpui::{App, Context, IntoElement, ParentElement, Render, Styled, Window, list, px};
use selixyyap_chat::Surface;
use selixyyap_gpui_call::popup_layer;
use selixyyap_gpui_kit::{Panel, Scrollbar, ScrollbarOverlay, color, metrics, notice_shown, theme};
use selixyyap_gpui_session::Session;

use super::Sidebar;
use crate::{
    common::{LIST_BOTTOM_PADDING, context_menu, list_viewport, list_width},
    sidebar::draw::{header, line},
};

const SERVER_TOP_PADDING: f32 = 12.0;

impl Render for Sidebar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        Session::sync_later(&self.session, window);
        let popup = popup_layer(self, cx);
        let viewport = list_viewport(self.session.read(cx).state());
        let chat = Session::chat(&self.session, Surface::default(), cx);
        let (rows, scroll) = self.rows.shared();
        let (session, view) = (self.session.clone(), cx.entity());
        if self.menu.is_some() && !self.focus.contains_focused(window, cx) {
            window.focus(&self.focus);
        }
        let menu = self.menu.as_ref().map(|opened| {
            let view = view.clone();
            let dismiss = move |_: &mut Window, cx: &mut App| {
                view.update(cx, Sidebar::close_menu);
            };
            let folding = self.folding(&opened.place, cx);
            let focus = &self.focus;
            context_menu(&self.session, opened, folding.as_ref(), focus, dismiss, cx)
        });
        let top = header(
            &self.session,
            self.server.as_deref(),
            &view,
            &self.header_bounds,
            cx,
        );
        let colors = theme(cx);
        let (top_padding, inset) = if self.server.is_some() {
            (SERVER_TOP_PADDING, -metrics::BORDER)
        } else {
            (metrics::SPACE_XS, 0.0)
        };
        let corner = if notice_shown(cx) {
            0.0
        } else {
            metrics::RADIUS_MD
        };
        let bar = ScrollbarOverlay::new("sidebar-bar", scroll.clone()).kind(Scrollbar::ThinFade);
        let lines = list(scroll, move |index, _, cx| {
            line(rows.get(index), &session, &view, &chat, cx)
        });
        Panel::new(list_width(cx))
            .border_t(px(metrics::BORDER))
            .border_l(px(metrics::BORDER))
            .border_color(color(colors.outline))
            .rounded_tl(px(corner))
            .header(top)
            .child(
                viewport.child(
                    bar.on(lines
                        .size_full()
                        .ml(px(inset))
                        .pt(px(top_padding))
                        .pb(px(LIST_BOTTOM_PADDING))),
                ),
            )
            .children(menu)
            .children(popup)
    }
}
