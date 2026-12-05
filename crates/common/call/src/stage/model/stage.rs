use selixyyap_core::voice;

use super::{Slot, Stage};

impl<'a> Stage<'a> {
    pub fn of(voice: &'a voice::State) -> Self {
        Self {
            participants: if voice.active() {
                &voice.participants
            } else {
                &[]
            },
            sharing: voice.sharing.is_some(),
        }
    }

    pub fn streams(&self) -> impl Iterator<Item = usize> + '_ {
        self.participants
            .iter()
            .enumerate()
            .filter(|(_, person)| person.streaming && person.video.is_some() && !person.local)
            .map(|(index, _)| index)
    }

    pub fn before(&self) -> usize {
        usize::from(self.sharing) + self.streams().count()
    }

    pub(crate) fn index(&self, id: &str) -> Option<usize> {
        self.participants.iter().position(|person| person.id == id)
    }

    pub fn slots(&self) -> Vec<Slot> {
        self.sharing
            .then_some(Slot::OwnScreen)
            .into_iter()
            .chain(self.streams().map(Slot::Stream))
            .chain((0..self.participants.len()).map(Slot::Person))
            .collect()
    }
}
