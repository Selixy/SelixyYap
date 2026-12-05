use std::sync::Arc;

use gpui::{Context, DismissEvent, Entity, EventEmitter, RenderImage, Subscription, Task, Window};
use selixyyap_call::{Sources, go_live};
use selixyyap_core::voice::StreamQuality;
use selixyyap_gpui_session::Session;

use super::listing::list;
use crate::common::command;

pub(super) struct Listed {
    pub(super) sources: Sources,
    pub(super) pictures: Vec<Option<Arc<RenderImage>>>,
    pub(super) switching: bool,
}

pub(crate) struct SharePicker {
    pub(super) session: Entity<Session>,
    pub(super) listed: Option<Listed>,
    pub(super) pick: usize,
    pub(super) quality: StreamQuality,
    _listing: Task<()>,
    _follows: [Subscription; 2],
}

impl EventEmitter<DismissEvent> for SharePicker {}

impl SharePicker {
    pub(crate) fn new(
        session: Entity<Session>,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        let ended = cx.observe(&session, |_, session, cx| {
            if !session.read(cx).state().voice.active() {
                cx.emit(DismissEvent);
            }
        });
        let freed = cx.on_release(|picker, cx| {
            let pictures = picker.listed.take().map(|listed| listed.pictures);
            for image in pictures.into_iter().flatten().flatten() {
                cx.drop_image(image, None);
            }
        });
        let quality = session.read(cx).state().voice.quality;
        Self {
            session,
            listed: None,
            pick: 0,
            quality,
            _listing: list(cx),
            _follows: [ended, freed],
        }
    }

    pub(super) fn go(&mut self, cx: &mut Context<'_, Self>) {
        let Some(listed) = &self.listed else {
            return;
        };
        let picked = listed.sources.sources.get(self.pick).cloned();
        let chosen = go_live(picked, listed.switching, self.quality);
        command(&self.session, chosen, cx);
        cx.emit(DismissEvent);
    }

    pub(super) fn set(&mut self, change: impl FnOnce(&mut Self), cx: &mut Context<'_, Self>) {
        change(self);
        cx.notify();
    }
}
