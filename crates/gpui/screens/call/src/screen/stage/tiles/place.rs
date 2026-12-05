use gpui::{Context, Div, ParentElement, SharedString, Styled, Window, div, px};
use selixyyap_call::{Rect, Slot, Stage, shown_at, tiles};
use selixyyap_chat::ChatContext;
use selixyyap_core::voice::State;

use super::{content::face, tile::tile};
use crate::{
    screen::stage::CallStage,
    video::{Source, Wanted},
};

const OWN_SCREEN: &str = "share:own";

pub(super) struct Placed {
    pub(super) place: usize,
    pub(super) slot: Slot,
    pub(super) rect: Rect,
    size: (u32, u32),
    large: bool,
}

pub(super) fn source_of(voice: &State, slot: Slot) -> Option<(SharedString, Source)> {
    let watched = |id: &str| {
        let watching = voice.watching.as_ref().filter(|seen| seen.user == id)?;
        let frames = watching.frames.clone()?;
        let key = SharedString::from(format!("stream:{id}"));
        Some((key, Source::Frames(frames)))
    };
    match slot {
        Slot::OwnScreen => {
            let frames = voice.sharing.as_ref()?.frames.clone();
            Some((OWN_SCREEN.into(), Source::Frames(frames)))
        }
        Slot::Stream(index) => watched(&voice.participants.get(index)?.id),
        Slot::Person(index) => {
            let person = voice.participants.get(index)?;
            match &person.video {
                Some(feed) => Some((person.id.clone().into(), Source::Feed(feed.clone()))),
                None if person.streaming && !person.local => watched(&person.id),
                None => None,
            }
        }
    }
}

pub(in crate::screen::stage) fn grid(
    stage: &mut CallStage,
    chat: &ChatContext,
    window: &mut Window,
    cx: &mut Context<'_, CallStage>,
) -> Div {
    let voice = &stage.session.read(cx).state().voice;
    let area = (f32::from(stage.area.width), f32::from(stage.area.height));
    if area.0 <= 0.0 || area.1 <= 0.0 {
        stage.screens.place(Vec::new(), window);
        return div();
    }
    let seen = Stage::of(voice);
    let slots = seen.slots();
    let focused = stage.focus.as_ref().and_then(|focus| seen.slot(focus));
    let (rects, content) = tiles(slots.len(), focused, area, false);
    let scrolled = -f32::from(stage.scroll.offset().y);
    let scale = window.scale_factor();
    let placed: Vec<Placed> = slots
        .into_iter()
        .zip(rects)
        .enumerate()
        .filter_map(|(place, (slot, rect))| {
            let size = shown_at(rect, scrolled, area.1, scale)?;
            Some(Placed {
                place,
                slot,
                rect,
                size,
                large: focused == Some(place),
            })
        })
        .collect();
    let wanted = placed.iter().filter_map(|placed| {
        let (key, source) = source_of(voice, placed.slot)?;
        Some(Wanted {
            key,
            source,
            size: placed.size,
            large: placed.large,
        })
    });
    stage.screens.place(wanted.collect(), window);
    let faces: Vec<_> = placed
        .iter()
        .map(|placed| {
            let image =
                source_of(voice, placed.slot).and_then(|(key, _)| stage.screens.image(&key));
            face(voice, placed, (image, chat), cx)
        })
        .collect();
    let shown: Vec<_> = placed
        .iter()
        .zip(faces)
        .map(|(placed, face)| tile(placed, face, cx))
        .collect();
    div().relative().w_full().h(px(content)).children(shown)
}
