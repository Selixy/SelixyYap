use std::sync::Arc;

use gpui::{IntoElement, SharedString};
use selixyyap_core::{chat::Activities, selixyyap_discord::activity};
use selixyyap_gpui_kit::Icon;

pub(super) const PLAYING: u8 = 1;

#[derive(IntoElement)]
pub struct StatusLine {
    pub(super) id: SharedString,
    pub(super) activities: Activities,
    pub(super) line: Option<SharedString>,
    pub(super) voice: Option<(Arc<str>, bool)>,
}

impl StatusLine {
    pub fn new(
        id: impl Into<SharedString>,
        activities: &Activities,
        line: Option<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            activities: activities.clone(),
            line,
            voice: None,
        }
    }

    pub fn voice(mut self, place: Option<(Arc<str>, bool)>) -> Self {
        self.voice = place;
        self
    }
}

pub(super) fn glyph(kind: u8) -> Option<Icon> {
    Some(match kind {
        PLAYING => Icon::Gamepad,
        2 => Icon::Music,
        3 => Icon::Tv,
        4 => Icon::Video,
        5 => Icon::Trophy,
        _ => return None,
    })
}

pub(super) fn parts(activities: &Activities, line: Option<&str>) -> (activity::Subline, String) {
    let subline = activity::subline(activities, line);
    let words = subline.name.as_deref().or(line).unwrap_or_default();
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    (subline, words)
}

impl StatusLine {
    pub fn blank(activities: &Activities, line: Option<&str>, voice: bool) -> bool {
        let (subline, words) = parts(activities, line);
        words.is_empty() && glyph(subline.icon).is_none() && !voice
    }
}
