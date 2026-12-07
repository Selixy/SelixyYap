use gpui::{Context, Entity, Window};
use selixyyap_chat::{ChatEvent, Surface};
use selixyyap_core::{
    application::Action,
    chat::{ChatMessage, Fetch},
};
use selixyyap_gpui_session::Session;
use selixyyap_side::gallery;

use super::{Kind, Shown, Viewer};
use crate::overlay::viewer::media::Zoom;

fn kind(message: &ChatMessage, index: usize) -> Option<Kind> {
    let attachment = message.attachments.get(index)?;
    Some(if attachment.image {
        Kind::Picture
    } else if attachment.video {
        Kind::Video
    } else if message.voice.is_some() {
        Kind::Voice
    } else {
        Kind::File
    })
}

impl Viewer {
    pub(super) fn heard(
        &mut self,
        _session: &Entity<Session>,
        event: &ChatEvent,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        match event {
            ChatEvent::Attachment { item, index } => {
                self.request(item.clone(), *index, window, cx);
            }
            ChatEvent::Save { item, index } => self.save_file(item.clone(), *index, cx),
            _ => {}
        }
    }

    pub(in crate::overlay::viewer) fn request(
        &mut self,
        item: String,
        index: usize,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let state = self.session.read(cx).state();
        let Some(message) = state.message(&item) else {
            return;
        };
        let Some(kind) = kind(message, index) else {
            return;
        };
        if message.attachments[index].fetch == Fetch::Locked {
            self.dispatch(Action::BridgeFetch { item, index }, cx);
            return;
        }
        self.show(Shown { item, index, kind }, window, cx);
    }

    fn show(&mut self, shown: Shown, window: &mut Window, cx: &mut Context<'_, Self>) {
        self.leave(Some(shown.kind), cx);
        let still = Session::chat(&self.session, Surface::Timeline, cx).reduced_motion;
        if self.shown.is_none() || self.zoom.closing {
            self.zoom = Zoom::open(still);
        } else {
            self.zoom.set_zoomed(false);
        }
        self.menu = false;
        self.texture.clear(window);
        self.time = 0;
        self.hold.take(window, cx);
        self.shown = Some(shown.clone());
        self.start(&shown, window, cx);
        cx.notify();
    }

    pub(in crate::overlay::viewer) fn step(
        &mut self,
        by: isize,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(shown) = &self.shown else {
            return;
        };
        let Some(message) = self.session.read(cx).state().message(&shown.item) else {
            return;
        };
        let media = gallery(message, true);
        let Some(place) = media.iter().position(|&index| index == shown.index) else {
            return;
        };
        let next = media[(place as isize + by).rem_euclid(media.len() as isize) as usize];
        if next != shown.index {
            let item = shown.item.clone();
            self.request(item, next, window, cx);
        }
    }
}
