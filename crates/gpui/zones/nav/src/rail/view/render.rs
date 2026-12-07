use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, list, px};
use selixyyap_chat::Surface;
use selixyyap_gpui_kit::{
    Level, Scrollbar, ScrollbarOverlay, Separator, bottom_fade, color, ground, metrics, theme,
};
use selixyyap_gpui_session::Session;

use super::Rail;
use crate::{
    common::{LIST_BOTTOM_PADDING, context_menu, list_viewport},
    rail::draw::{home_button, rail_row},
};

const DIVIDER_WIDTH: f32 = 32.0;

impl Render for Rail {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        Session::sync_later(&self.session, window);
        let colors = theme(cx);
        let chat = Session::chat(&self.session, Surface::default(), cx);
        let (rows, scroll) = self.rows.shared();
        let (session, view) = (self.session.clone(), cx.entity());
        if self.menu.is_some() && !self.focus.contains_focused(window, cx) {
            window.focus(&self.focus);
        }
        let menu = self.menu.as_ref().map(|opened| {
            let view = view.clone();
            let dismiss = move |_: &mut Window, cx: &mut gpui::App| {
                view.update(cx, Rail::close_menu);
            };
            let folding = self.folding(&opened.place, cx);
            let focus = &self.focus;
            context_menu(&self.session, opened, folding.as_ref(), focus, dismiss, cx)
        });
        let divider = div().flex().flex_none().justify_center().child(
            Separator::horizontal()
                .w(px(DIVIDER_WIDTH))
                .mb(px(metrics::SPACE_XS))
                .bg(color(colors.outline)),
        );
        let bar = ScrollbarOverlay::new("rail-bar", scroll.clone()).kind(Scrollbar::ThinFade);
        let tiles = list(scroll, move |index, _, cx| {
            rail_row(rows.get(index), &session, &view, &chat, cx)
        });
        let viewport = list_viewport(self.session.read(cx).state());
        ground(cx, Level::Higher, colors.rail)
            .flex()
            .flex_col()
            .flex_none()
            .h_full()
            .w(px(metrics::RAIL_WIDTH))
            .child(home_button(
                &self.session,
                &cx.entity(),
                &self.home,
                self.hovered_id() == Some("rail-home"),
                cx,
            ))
            .child(divider)
            .child(
                viewport
                    .child(bar.on(tiles.flex_1().w_full().pb(px(LIST_BOTTOM_PADDING))))
                    .child(bottom_fade(cx, Level::Higher, colors.rail)),
            )
            .children(menu)
    }
}
