use gpui::{
    AnyElement, App, Context, Corner, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, Styled, Window, div, px,
};
use selixyyap_chat::Surface;
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{Icon, Popout, Scroller, metrics};
use selixyyap_gpui_session::Session;

use super::{Pinned, listed};
use crate::{
    found::common::{entry_card, head, jumping, note, waiting},
    overlay::{dismissing, escapes},
};

const WIDTH: f32 = 420.;
const LEAST: f32 = 200.;
const HEIGHT_SHARE: f32 = 0.8;

fn close(session: &Entity<Session>) -> impl Fn(&mut Window, &mut App) + 'static {
    let session = session.clone();
    move |_, cx| {
        session.update(cx, |session, cx| {
            session.dispatch(Action::ShowPins(false), cx);
        });
    }
}

fn jump(session: &mut Session, item: String, cx: &mut Context<'_, Session>) {
    session.dispatch(Action::ShowPins(false), cx);
    session.dispatch(Action::Jump(item), cx);
}

impl Pinned {
    fn body(&self, cx: &Context<'_, Self>) -> Option<AnyElement> {
        let state = self.session.read(cx).state();
        let body = match &listed(state)?.messages {
            None => waiting(tr("header_popovers.loading_pinned_messages"), cx),
            Some(Err(error)) => note(Some(Icon::Pin), error.clone(), cx),
            Some(Ok(messages)) if messages.is_empty() => {
                let words = if state.selected_room().is_some_and(|room| room.direct) {
                    tr("header_popovers.this_conversation_doesn_t_have_any_pinne")
                } else {
                    tr("header_popovers.this_channel_doesn_t_have_any_pinned_mes")
                };
                note(Some(Icon::Pin), words, cx)
            }
            Some(Ok(_)) => {
                let chat = jumping(&self.session, Surface::Pins, jump, cx);
                let cards = self.feed.entries();
                let cards = cards
                    .iter()
                    .map(|entry| entry_card(entry, chat.clone(), cx));
                let list = div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .p(px(metrics::SPACE_XS))
                    .children(cards);
                return Some(Scroller::new("pins").child(list).into_any_element());
            }
        };
        Some(body.into_any_element())
    }
}

impl Render for Pinned {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let root = div().absolute();
        let Some(body) = self.body(cx) else {
            return root;
        };
        Session::sync_later(&self.session, window);
        let title = tr("header_popovers.pinned_messages");
        let closing = close(&self.session);
        let panel = div()
            .track_focus(self.hold.handle())
            .on_key_down(move |event, window, cx| {
                if escapes(event) {
                    cx.stop_propagation();
                    closing(window, cx);
                }
            })
            .flex()
            .flex_col()
            .w(px(WIDTH))
            .min_h(px(LEAST))
            .max_h(window.viewport_size().height * HEIGHT_SHARE)
            .overflow_hidden()
            .child(head(Icon::Pin, title, cx))
            .child(body);
        let popout = Popout::new("pins-popout", self.anchor)
            .anchor(Corner::TopRight)
            .on_dismiss(dismissing(&self.session, self.top, close(&self.session)))
            .child(panel);
        root.child(popout)
    }
}
