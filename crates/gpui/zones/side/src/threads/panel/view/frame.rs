use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Render, Styled, Window,
    div, list, px,
};
use selixyyap_chat::Surface;
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{
    ButtonSize, HeaderBar, Icon, IconButton, Level, Panel, PanelEdge, Scrollbar, ScrollbarOverlay,
    metrics,
};
use selixyyap_gpui_session::Session;
use selixyyap_side::{THREAD_LEAST, THREAD_WIDTH};

use super::row::{item, start};
use crate::{
    found::{send, waiting},
    overlay::escapes,
    threads::panel::state::ThreadPanel,
};

impl ThreadPanel {
    fn header(&self, cx: &Context<'_, Self>) -> HeaderBar {
        let state = self.session.read(cx).state();
        let name = state
            .aside_room()
            .map_or_else(String::new, |room| room.name.clone());
        let expand = IconButton::new("thread-expand", Icon::Maximize)
            .size(ButtonSize::Sm)
            .tooltip(tr("thread.open_in_full_view"))
            .on_click({
                let send = send(&self.session, || Action::ExpandAside);
                move |_, window, cx| send(window, cx)
            });
        let close = IconButton::new("thread-close", Icon::X)
            .size(ButtonSize::Sm)
            .tooltip(tr("thread.close_thread"))
            .on_click({
                let send = send(&self.session, || Action::CloseAside);
                move |_, window, cx| send(window, cx)
            });
        HeaderBar::new()
            .icon(Icon::Thread)
            .title(name)
            .tool(expand)
            .tool(close)
    }

    fn messages(&self, cx: &Context<'_, Self>) -> AnyElement {
        let state = self.session.read(cx).state();
        let ready = state.aside.as_ref().is_some_and(|aside| aside.ready);
        if self.rows.is_empty() {
            let body = div().flex().flex_col().flex_1().justify_end();
            return if ready {
                body.child(start(state, cx)).into_any_element()
            } else {
                let words = tr("timeline.view.loading_conversation");
                body.child(waiting(words, cx)).into_any_element()
            };
        }
        let chat = Session::chat(&self.session, Surface::Thread, cx);
        let (rows, session) = (self.rows.clone(), self.session.clone());
        let editor = self.editor.clone();
        let messages = list(self.list.clone(), move |index, _, cx| {
            item(&rows, index, &chat, &session, editor.as_ref(), cx)
        });
        let messages = messages.flex_1().w_full().pb(px(metrics::SPACE_XS));
        ScrollbarOverlay::new("thread-bar", self.list.clone())
            .kind(Scrollbar::Auto)
            .on(messages)
            .into_any_element()
    }
}

impl Render for ThreadPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let state = self.session.read(cx).state();
        if self.room.is_none() || state.search_shown().is_some() {
            return div().into_any_element();
        }
        Session::sync_later(&self.session, window);
        let taken = px(metrics::RAIL_WIDTH + metrics::SIDEBAR_WIDTH + THREAD_LEAST);
        let room = f32::from(window.viewport_size().width - taken);
        let width = THREAD_WIDTH.min(room).max(THREAD_LEAST);
        let close = send(&self.session, || Action::CloseAside);
        let busy = self.editing(cx) || state.aside_compose().is_some();
        let content = div()
            .track_focus(&self.focus)
            .on_key_down(move |event, window, cx| {
                if escapes(event) && !busy {
                    cx.stop_propagation();
                    close(window, cx);
                }
            })
            .flex()
            .flex_col()
            .size_full()
            .overflow_hidden()
            .child(self.messages(cx))
            .child(self.composer(cx));
        Panel::new(width)
            .level(Level::Chat)
            .edge(PanelEdge::Start)
            .header(self.header(cx))
            .child(content)
            .into_any_element()
    }
}
