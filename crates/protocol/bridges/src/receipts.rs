use std::collections::{BTreeSet, HashMap, VecDeque};

use super::{actor::Bridges, wire::{Line, Message}};
use selixyyap_model::chat::Receipt;

const KEPT: usize = 4096;

#[derive(Clone, Debug, Default)]
pub struct Acks {
    delivered: BTreeSet<String>,
    read: BTreeSet<String>,
}

impl Acks {
    pub fn level(&self, others: usize) -> Receipt {
        let reached = self.delivered.union(&self.read).count();
        if self.read.len() >= others {
            Receipt::Read
        } else if reached >= others {
            Receipt::Delivered
        } else {
            Receipt::Sent
        }
    }
}

#[derive(Default)]
pub struct Receipts {
    rooms: HashMap<String, HashMap<String, Acks>>,
    order: VecDeque<(String, String)>,
}

impl Receipts {
    pub fn note(&mut self, room: &str, message: &str, read: bool, sender: &str) {
        let acks = self.rooms.entry(room.to_owned()).or_default();
        if !acks.contains_key(message) {
            self.order.push_back((room.to_owned(), message.to_owned()));
        }
        let acks = acks.entry(message.to_owned()).or_default();
        let kind = if read { &mut acks.read } else { &mut acks.delivered };
        kind.insert(sender.to_owned());
        while self.order.len() > KEPT {
            if let Some((old, id)) = self.order.pop_front() {
                if let Some(held) = self.rooms.get_mut(&old) {
                    held.remove(&id);
                }
            }
        }
    }

    pub fn levels(&self, room: &str, others: usize) -> HashMap<String, Receipt> {
        let Some(held) = self.rooms.get(room) else {
            return HashMap::new();
        };
        held.iter().map(|(id, acks)| (id.clone(), acks.level(others))).collect()
    }
}

impl Bridges {
    pub(super) fn others_of(&self, room: &str) -> usize {
        self.rooms
            .get(room)
            .filter(|known| known.group.is_group)
            .map_or(1, |known| (known.members as usize).saturating_sub(1).max(1))
    }

    pub(super) fn learned(&mut self, room: &str, page: &[Message]) -> HashMap<String, Receipt> {
        for message in page.iter().filter(|message| message.mine) {
            for sender in &message.delivered {
                self.receipts.note(room, &message.id, false, sender);
            }
            for sender in &message.read {
                self.receipts.note(room, &message.id, true, sender);
            }
        }
        self.receipts.levels(room, self.others_of(room))
    }

    pub(super) fn receipt_event(&mut self, line: &Line) {
        let field = |name: &str| {
            line.data
                .as_ref()
                .and_then(|data| data.get(name))
                .and_then(|value| value.as_str())
                .unwrap_or_default()
                .to_owned()
        };
        let (room, message, kind) = (field("chat"), field("message"), field("kind"));
        if room.is_empty() || message.is_empty() || !matches!(kind.as_str(), "delivered" | "read") {
            return;
        }
        self.receipts.note(&room, &message, kind == "read", &field("sender"));
        let others = self.others_of(&room);
        let Some(open) = self.open.as_mut().filter(|open| open.room == room) else {
            return;
        };
        let levels = self.receipts.levels(&room, others);
        open.view.levels = levels;
        self.show_again(&room);
    }
}
