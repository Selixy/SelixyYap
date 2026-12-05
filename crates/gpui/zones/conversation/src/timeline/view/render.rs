use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Render, Styled, Window,
    div, list, prelude::FluentBuilder, px,
};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{Button, ButtonSize, Scrollbar, ScrollbarOverlay, color, metrics, theme};
use selixyyap_gpui_session::Session;

use super::{
    empty::empty,
    rows::{Scene, item},
};
use crate::timeline::Timeline;

fn present_bar(cx: &mut Context<'_, Timeline>) -> impl IntoElement + use<> {
    let theme = theme(cx);
    let back = cx.listener(|timeline, _, _, cx| {
        timeline.to_present = true;
        timeline.session.update(cx, |session, cx| {
            session.dispatch(Action::JumpToPresent, cx);
        });
    });
    let bar = div()
        .id("present-bar")
        .occlude()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_MD))
        .pl(px(metrics::SPACE_MD))
        .pr(px(metrics::SPACE_SM))
        .py(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_MD))
        .border_1()
        .border_color(color(theme.line))
        .bg(color(theme.raised))
        .shadow_md()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .font_weight(FontWeight::MEDIUM)
        .child(tr("timeline.view.you_re_viewing_older_messages"))
        .child(
            Button::new("jump-to-present", tr("timeline.view.jump_to_present"))
                .size(ButtonSize::Sm)
                .on_click(back),
        );
    div()
        .absolute()
        .bottom(px(metrics::SPACE_XS))
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .child(bar)
}

impl Render for Timeline {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        Session::sync_later(&self.session, window);
        let scene = Scene {
            ctx: self.chat(cx),
            marks: self.marks.clone(),
            session: self.session.clone(),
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
        if std::mem::replace(&mut self.shown_top, top) != top && self.pending.is_none() {
            self.report_current(cx);
        }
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
            .child(messages)
            .child(bar)
            .when(self.marks.detached, |area| area.child(present_bar(cx)))
    }
}
