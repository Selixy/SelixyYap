use gpui::{App, ElementId, Entity, Window};

#[derive(Default)]
pub(crate) struct Track {
    own: bool,
    zone: bool,
    was: bool,
    plays: u64,
}

impl Track {
    pub(crate) fn hover(&mut self, on: bool) -> bool {
        let changed = self.own != on;
        self.own = on;
        changed
    }

    pub(crate) fn group(&mut self, on: bool) -> bool {
        let changed = self.zone != on;
        self.zone = on;
        changed
    }

    pub(crate) fn plays(&mut self, hovered: bool) -> u64 {
        if hovered && !self.was {
            self.plays += 1;
        }
        self.was = hovered;
        self.plays
    }

    pub(crate) fn hovered(&self, host: bool) -> bool {
        self.own || self.zone || host
    }
}

pub(crate) fn track(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<Track> {
    window.with_id(id.clone(), |window| {
        window.use_keyed_state("name-motion", cx, |_, _| Track::default())
    })
}
