use gpui::{Context, Task};
use selixyyap_call::{Glance, Sources, glance, list_sources};
use selixyyap_core::stream_worker::{Shareable, Source, portal_picks};
use tokio::sync::mpsc::UnboundedReceiver;

use super::picker::{Listed, SharePicker};
use crate::video::rendered;

pub(super) fn list(cx: &mut Context<'_, SharePicker>) -> Task<()> {
    let listing = list_sources();
    cx.spawn(async move |picker, cx| {
        let listing = listing.await.unwrap_or_default();
        let Ok(mut pictures) = picker.update(cx, |picker, cx| picker.listed(&listing, cx)) else {
            return;
        };
        while let Some(seen) = pictures.recv().await {
            if picker
                .update(cx, |picker, cx| picker.seen(seen, cx))
                .is_err()
            {
                break;
            }
        }
    })
}

impl SharePicker {
    fn listed(
        &mut self,
        listing: &[Shareable],
        cx: &mut Context<'_, Self>,
    ) -> UnboundedReceiver<Glance> {
        let sources = Sources::sort(listing, portal_picks());
        let switching = self.session.read(cx).state().voice.sharing.is_some();
        let alone = sources.dialog_alone(switching);
        let displays = if alone { vec![] } else { sources.displays() };
        let pictures = vec![None; sources.screens.len()];
        self.listed = Some(Listed {
            sources,
            pictures,
            switching,
        });
        if alone {
            self.go(cx);
        }
        cx.notify();
        glance(displays)
    }

    fn seen(&mut self, seen: Glance, cx: &mut Context<'_, Self>) {
        let Some(listed) = &mut self.listed else {
            return;
        };
        let shown = Source::Display(seen.screen);
        let at = listed
            .sources
            .sources
            .iter()
            .position(|source| *source == shown);
        let Some(slot) = at.and_then(|at| listed.pictures.get_mut(at)) else {
            return;
        };
        let image = rendered(seen.width, seen.height, seen.rgba);
        if let Some(old) = std::mem::replace(slot, image) {
            cx.drop_image(old, None);
        }
        cx.notify();
    }
}
