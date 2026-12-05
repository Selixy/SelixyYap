use gpui::{
    Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Window, div,
};
use selixyyap_chat::Surface;
use selixyyap_core::ring::Ringer;
use selixyyap_gpui_session::Session;

use super::cards::{incoming, switch};
use crate::common::observe_prefs;

pub struct CallOverlay {
    pub(super) session: Entity<Session>,
    pub(super) ringer: Option<Ringer>,
    pub(super) ready: bool,
    _follows: [Subscription; 2],
}

impl CallOverlay {
    pub fn new(session: Entity<Session>, _window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        let follows = [
            cx.observe(&session, |overlay, _, cx| {
                overlay.follow(cx);
                cx.notify();
            }),
            observe_prefs(cx),
        ];
        let mut overlay = Self {
            session,
            ringer: None,
            ready: false,
            _follows: follows,
        };
        overlay.follow(cx);
        overlay
    }
}

impl Render for CallOverlay {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        Session::sync_later(&self.session, window);
        let chat = Session::chat(&self.session, Surface::default(), cx);
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .children(incoming(&self.session, chat, cx))
            .children(switch(&self.session, cx))
    }
}
