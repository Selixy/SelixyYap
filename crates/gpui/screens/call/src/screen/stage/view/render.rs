use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use selixyyap_call::{dm_call_shown, panel_height, voice_here, voice_panel};
use selixyyap_chat::Surface;
use selixyyap_gpui_kit::{color, metrics, theme};
use selixyyap_gpui_session::Session;

use super::CallStage;
use crate::{
    panels::popup_layer,
    screen::stage::join::{invite, join_view},
};

impl Render for CallStage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let state = self.session.read(cx).state();
        let panel = voice_panel(state);
        let here = voice_here(state);
        let direct = !panel && dm_call_shown(state).is_some();
        if !((panel || direct) && here) {
            self.screens.place(Vec::new(), window);
        }
        if !(panel || direct) {
            return div();
        }
        Session::sync_later(&self.session, window);
        let chat = Session::chat(&self.session, Surface::default(), cx);
        let body = if here {
            self.call_panel(chat, window, cx).into_any_element()
        } else if panel {
            join_view(&self.session, cx)
        } else {
            invite(&self.session, chat, cx)
        };
        let colors = theme(cx);
        let root = div()
            .flex()
            .flex_col()
            .w_full()
            .bg(color(colors.stage))
            .child(body)
            .children(popup_layer(self, cx));
        if panel {
            return root.flex_1().min_h_0().h_full();
        }
        let room = f32::from(window.viewport_size().height) - metrics::HEADER_HEIGHT;
        let height = panel_height(room, self.focus.is_some(), here);
        root.flex_none()
            .h(px(height))
            .border_b(px(metrics::BORDER))
            .border_color(color(colors.edge))
    }
}
