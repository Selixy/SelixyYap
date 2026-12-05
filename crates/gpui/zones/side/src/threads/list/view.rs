use gpui::{
    AnyElement, App, Context, Corner, Div, Entity, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Render, Styled, Window, div, list, px,
};
use selixyyap_core::{
    application::{Action, ThreadFrom},
    chat::Permission,
    i18n::tr,
};
use selixyyap_gpui_kit::{
    Button, ButtonSize, Glyph, Icon, Popout, ScrollbarOverlay, color, metrics, theme,
};
use selixyyap_gpui_session::Session;

use super::{Threads, card::entry};
use crate::{
    found::{note, send},
    overlay::{dismissing, escapes},
    threads::common::loading_line,
};

const WIDTH: f32 = 480.0;
const LEAST: f32 = 400.0;
const SLOT: f32 = 80.0;
const HEIGHT_SHARE: f32 = 0.8;
const SEARCH_WIDTH: f32 = 248.0;

fn close(session: &Entity<Session>) -> impl Fn(&mut Window, &mut App) + 'static {
    send(session, || Action::ShowThreads(false))
}

impl Threads {
    fn head(&self, room: &str, cx: &Context<'_, Self>) -> Div {
        let app = self.session.read(cx).app();
        let theme = theme(cx);
        let search = app
            .may(room, Permission::ReadHistory)
            .then(|| div().w(px(SEARCH_WIDTH)).child(self.query.input.clone()));
        let (public, private) = app.thread_starts(room);
        let start = send(&self.session, || Action::NewThread {
            message: None,
            from: ThreadFrom::List,
        });
        let create = (public || private).then(|| {
            Button::new("threads-create", tr("header_popovers.create"))
                .size(ButtonSize::Sm)
                .on_click(move |_, window, cx| start(window, cx))
        });
        let title = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(metrics::SPACE_XS))
            .child(Glyph::new(Icon::Thread).color(color(theme.secondary)))
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(color(theme.text))
                    .child(tr("common.threads")),
            );
        let divider = div()
            .flex_none()
            .w(px(metrics::BORDER))
            .h(px(metrics::HEADER_DIVIDER_HEIGHT))
            .bg(color(theme.outline_chat));
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(metrics::SPACE_MD))
            .w_full()
            .h(px(metrics::HEADER_HEIGHT))
            .px(px(metrics::SPACE_MD))
            .border_b_1()
            .border_color(color(theme.outline_chat))
            .child(title)
            .child(divider)
            .children(search)
            .child(div().flex_1())
            .children(create)
    }

    fn body(&self, cx: &Context<'_, Self>) -> AnyElement {
        if let Some(words) = &self.note {
            return note(None, words.clone(), cx).into_any_element();
        }
        if self.entries.is_empty() {
            let title = tr("header_popovers.there_are_no_threads");
            let words = tr("header_popovers.stay_focused_on_a_conversation_with_a_th");
            return div()
                .flex()
                .flex_col()
                .child(note(Some(Icon::Thread), title, cx))
                .child(note(None, words, cx))
                .into_any_element();
        }
        let entries = self.entries.clone();
        let session = self.session.clone();
        let rows = list(self.list.clone(), move |index, _, cx| {
            match entries.get(index) {
                Some(found) => entry(found, &session, cx).into_any_element(),
                None => loading_line(cx).into_any_element(),
            }
        });
        let rows = rows
            .flex_1()
            .w_full()
            .pt(px(metrics::SPACE_XS))
            .pr(px(metrics::SCROLLBAR_WIDTH));
        ScrollbarOverlay::new("threads-bar", self.list.clone())
            .on(rows)
            .into_any_element()
    }
}

impl Render for Threads {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let root = div().absolute();
        let Some(room) = &self.room else {
            return root;
        };
        Session::sync_later(&self.session, window);
        let closing = close(&self.session);
        let empty = self.query.is_empty(cx);
        let most = f32::from(window.viewport_size().height) * HEIGHT_SHARE;
        let wanted = metrics::HEADER_HEIGHT + self.list.item_count() as f32 * SLOT;
        let panel = div()
            .track_focus(self.hold.handle())
            .on_key_down(move |event, window, cx| {
                if escapes(event) && empty {
                    cx.stop_propagation();
                    closing(window, cx);
                }
            })
            .flex()
            .flex_col()
            .w(px(WIDTH))
            .h(px(wanted.max(LEAST).min(most)))
            .overflow_hidden()
            .child(self.head(room, cx))
            .child(self.body(cx));
        let popout = Popout::new("threads-popout", self.anchor)
            .anchor(Corner::TopRight)
            .on_dismiss(dismissing(&self.session, self.top, close(&self.session)))
            .child(panel);
        root.child(popout)
    }
}
