use super::{actor::Bridges, trusted, BridgeEvent};
use selixyyap_model::chat::Event;
use std::collections::BTreeSet;

impl Bridges {
    pub(super) fn vouches(&self, room: &str) -> bool {
        !self.protect
            || self.choices.get(room) == Some(&true)
            || self.sidecar_trusted.contains(room)
    }

    pub(super) fn refuses(&self, room: &str) -> bool {
        self.protect && self.choices.get(room) == Some(&false)
    }

    fn trusts(&self, room: &str) -> bool {
        !self.refuses(room) && (self.trusted.contains(room) || self.vouches(room))
    }

    pub(super) fn announce_trust(&mut self) {
        let now: BTreeSet<String> = self
            .rooms
            .keys()
            .filter(|room| self.trusts(room))
            .cloned()
            .collect();
        if now != self.announced {
            self.announced = now.clone();
            self.emit(Event::Bridge(BridgeEvent::MediaTrust(now)));
        }
    }

    pub(super) fn retrust(&mut self) {
        let Some(room) = self.open.as_ref().map(|open| open.room.clone()) else {
            return;
        };
        let (vouched, refused) = (self.vouches(&room), self.refuses(&room));
        if let Some(open) = self.open.as_mut() {
            if open.view.vouched == vouched && open.view.refused == refused {
                return;
            }
            open.view.vouched = vouched;
            open.view.refused = refused;
        }
        self.show_again(&room);
    }

    pub(super) fn sidecar_trusts(&mut self, room: &str, trusted: bool) {
        let changed = if trusted {
            self.sidecar_trusted.insert(room.to_owned())
        } else {
            self.sidecar_trusted.remove(room)
        };
        if changed {
            self.retrust();
        }
    }

    pub(super) fn choose_trust(&mut self, room: String, trusted: bool) {
        self.choices.insert(room, trusted);
        trusted::save_choices(&self.config.root, &self.choices);
        self.retrust();
        self.announce_trust();
    }

    pub(super) fn protect_media(&mut self, protect: bool) {
        if self.protect != protect {
            self.protect = protect;
            self.retrust();
            self.announce_trust();
        }
    }
}
