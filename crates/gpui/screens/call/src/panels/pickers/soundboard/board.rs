use gpui::{Context, DismissEvent, Entity, EventEmitter, Subscription};
use selixyyap_core::application::Action;
use selixyyap_gpui_session::Session;

use crate::common::dispatch;

pub(crate) struct SoundBoard {
    pub(super) session: Entity<Session>,
    _follows: Subscription,
}

impl EventEmitter<DismissEvent> for SoundBoard {}

impl SoundBoard {
    pub(crate) fn new(session: Entity<Session>, cx: &mut Context<'_, Self>) -> Self {
        let state = session.read(cx).state();
        let pictures: Vec<String> = state
            .voice
            .soundboard
            .iter()
            .flat_map(|groups| groups.iter())
            .flat_map(|group| &group.sounds)
            .filter_map(|sound| sound.picture.clone())
            .collect();
        if !pictures.is_empty() {
            dispatch(&session, Action::LoadPictures(pictures), cx);
        }
        let follows = cx.observe(&session, |_, session, cx| {
            if !session.read(cx).state().voice.active() {
                cx.emit(DismissEvent);
            }
            cx.notify();
        });
        Self {
            session,
            _follows: follows,
        }
    }
}
