use gpui::{AnyElement, Context, Entity, IntoElement, Render, Window, div};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{Notice, NoticeTone, set_notice_shown};
use selixyyap_gpui_session::Session;

use crate::common::signed_in;

pub struct Notices {
    session: Entity<Session>,
    dismissed: Option<String>,
}

impl Notices {
    pub fn new(session: Entity<Session>, _window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        cx.observe(&session, |notices, _, cx| notices.refresh(cx)).detach();
        Self {
            session,
            dismissed: None,
        }
    }

    fn voice_room(&self, cx: &Context<'_, Self>) -> Option<String> {
        let state = self.session.read(cx).state();
        state
            .voice
            .remote_disconnect
            .clone()
            .filter(|room| self.dismissed.as_ref() != Some(room) && !state.voice.active())
    }

    fn refresh(&self, cx: &mut Context<'_, Self>) {
        let state = self.session.read(cx).state();
        let shown = signed_in(state) && (self.voice_room(cx).is_some() || state.notice.is_some());
        set_notice_shown(cx, shown);
        cx.notify();
    }

    fn voice_elsewhere(&self, room: String, cx: &mut Context<'_, Self>) -> AnyElement {
        let session = self.session.clone();
        let reconnect = room.clone();
        let view = cx.entity();
        Notice::new(
            "notice-voice-elsewhere",
            NoticeTone::Warning,
            tr("notice.voice_disconnected_elsewhere"),
        )
        .action(tr("common.reconnect"), move |_, _, cx| {
            let room = reconnect.clone();
            session.update(cx, |session, cx| {
                session.dispatch(Action::RequestJoinVoice(room), cx);
            });
        })
        .on_close(move |_, _, cx| {
            let room = room.clone();
            view.update(cx, |notices, cx| {
                notices.dismissed = Some(room);
                notices.refresh(cx);
            });
        })
        .into_any_element()
    }

    fn core_notice(&self, notice: String) -> AnyElement {
        let session = self.session.clone();
        Notice::new("notice-core", NoticeTone::Danger, notice)
            .on_close(move |_, _, cx| {
                session.update(cx, |session, cx| {
                    session.dispatch(Action::DismissNotice, cx);
                });
            })
            .into_any_element()
    }
}

impl Render for Notices {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let state = self.session.read(cx).state();
        if !signed_in(state) {
            return div().into_any_element();
        }
        let elsewhere = self.voice_room(cx);
        let notice = state.notice.clone();
        match (elsewhere, notice) {
            (Some(room), _) => self.voice_elsewhere(room, cx),
            (None, Some(notice)) => self.core_notice(notice),
            (None, None) => div().into_any_element(),
        }
    }
}
