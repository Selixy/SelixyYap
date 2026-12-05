use super::{
    actor::Bridges,
    trusted,
    view::{Person, View},
    wire::Contact,
};

impl Bridges {
    pub(super) fn view_of(&self, room: &str) -> View {
        View {
            trusted: self.trusted.contains(room),
            vouched: self.vouches(room),
            refused: self.refuses(room),
            peer_avatar: self.peer_avatar(room),
            people: self.people.clone(),
            levels: self.receipts.levels(room, self.others_of(room)),
            ..View::default()
        }
    }

    fn peer_avatar(&self, room: &str) -> Option<String> {
        self.rooms
            .get(room)
            .filter(|known| known.members <= 2)
            .and_then(|known| known.avatar.clone())
    }

    pub(super) fn person(&mut self, contact: Contact) {
        let person = Person {
            name: contact.name,
            avatar: contact.avatar,
        };
        self.member_learned(&contact.id);
        self.people.insert(contact.id.clone(), person.clone());
        let Some(open) = self.open.as_mut() else {
            return;
        };
        open.view.people.insert(contact.id, person);
        let room = open.room.clone();
        self.show_again(&room);
    }

    pub(super) fn peer_changed(&mut self, room: &str) {
        let peer = self.peer_avatar(room);
        let Some(open) = self.open.as_mut().filter(|open| open.room == room) else {
            return;
        };
        if open.view.peer_avatar != peer {
            open.view.peer_avatar = peer;
            self.show_again(room);
        }
    }

    pub(super) fn remember_trust(&mut self) {
        let Some(open) = self.open.as_ref().filter(|open| open.view.trusted) else {
            return;
        };
        if self.trusted.insert(open.room.clone()) {
            trusted::save(&self.config.root, &self.trusted);
            self.announce_trust();
        }
    }
}
