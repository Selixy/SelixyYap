use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, Styled, Window, div, list,
    prelude::FluentBuilder, px,
};
use selixyyap_gpui_kit::{BottomFade, Scrollbar, ScrollbarOverlay, faded, metrics};
use selixyyap_gpui_session::Session;

use super::{
    bars::present_bar,
    empty::empty,
    rows::{Scene, item},
};
use crate::timeline::Timeline;

impl Render for Timeline {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        Session::sync_later(&self.session, window);
        self.settle(window, cx);
        let scene = Scene {
            ctx: self.chat(cx),
            marks: self.marks.clone(),
            session: self.session.clone(),
            flash: self.flash.clone(),
            editor: self.editor.clone(),
        };
        let area = div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .overflow_hidden();
        if self.rows.is_empty() {
            return area.child(empty(&scene, cx));
        }
        let top = self.list.logical_scroll_top().item_ix;
        let fade = Some(match self.paint.typing() {
            true => BottomFade {
                height: if top >= self.rows.len() {
                    metrics::TYPING_FADE_AT_BOTTOM
                } else {
                    metrics::TYPING_FADE_SCROLLED
                },
                clear: metrics::TYPING_HEIGHT,
            },
            false => BottomFade {
                height: metrics::SCROLL_FADE_HEIGHT,
                clear: 0.0,
            },
        });
        if std::mem::replace(&mut self.shown_top, top) != top && self.pending.is_none() {
            self.report_current(cx);
        }
        let twelve_hour = scene.ctx.clock.twelve_hour;
        let unread = self.unread_bar(twelve_hour, cx);
        let rows = self.rows.clone();
        let messages = list(self.list.clone(), move |index, _, cx| {
            item(&rows, index, &scene, cx)
        });
        let bar =
            ScrollbarOverlay::new("timeline-bar", self.list.clone()).kind(Scrollbar::AutoThemed);
        let scrolled = self.list.clone();
        let select = self.select.clone();
        let keys = select.clone();
        let messages = select.wrap(messages.size_full().pb(px(metrics::SPACE_LG)), move |by| {
            scrolled.scroll_by(by);
        });
        area.track_focus(&select.focus_handle())
            .on_key_down(move |event, window, cx| {
                if keys.key_down(event, window, cx) {
                    cx.stop_propagation();
                }
            })
            .child(faded(
                div().relative().size_full().child(messages).child(bar),
                fade,
            ))
            .children(unread)
            .when(self.marks.detached, |area| {
                area.child(present_bar(self.to_present, self.return_to.clone(), cx))
            })
    }
}
