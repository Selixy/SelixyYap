use selixyyap_core::voice;

use crate::{Focus, Stage};

pub fn focus_at_place(voice: &voice::State, place: Option<usize>) -> Option<Focus> {
    place.and_then(|place| Stage::of(voice).focus_at(place))
}

pub fn focus_gone(voice: &voice::State, focus: Option<&Focus>) -> bool {
    focus.is_some_and(|focus| Stage::of(voice).slot(focus).is_none())
}

pub fn follow_watched(
    voice: &voice::State,
    focus: &mut Option<Focus>,
    watched: &mut Option<String>,
) {
    let watching = voice
        .watching
        .as_ref()
        .map(|watching| watching.user.clone());
    if watching == *watched {
        return;
    }
    if let Some(user) = &watching {
        *focus = Some(Focus::Stream(user.clone()));
    } else if matches!(focus, Some(Focus::Stream(user)) if watched.as_ref() == Some(user)) {
        *focus = None;
    }
    *watched = watching;
}
