use std::sync::Arc;

use super::{
    translate,
    view::View,
    wire::Message,
};
use selixyyap_model::chat::{ChatMessage, Receipt};

pub const PAGE: usize = 50;

struct Held {
    wire: Message,
    shown: Arc<ChatMessage>,
}

pub struct Timeline {
    pub room: String,
    messages: Vec<Held>,
    pub view: View,
    oldest: Option<String>,
    pub start: bool,
    pub loading: bool,
}

impl Timeline {
    #[cfg(test)]
    pub fn new(room: String) -> Self {
        Self::with(room, View::default())
    }

    pub fn with(room: String, view: View) -> Self {
        Self {
            room,
            messages: Vec::new(),
            view,
            oldest: None,
            start: false,
            loading: true,
        }
    }

    pub fn before(&self) -> Option<&str> {
        self.oldest.as_deref()
    }

    pub fn items(&self) -> Vec<Arc<ChatMessage>> {
        self.messages.iter().map(|held| held.shown.clone()).collect()
    }

    pub fn newest_id(&self) -> Option<&str> {
        self.messages
            .last()
            .map(|held| translate::id_of(&held.shown.item))
    }

    pub fn attachment(&self, item: &str, index: usize) -> Option<&super::wire::Attachment> {
        let held = self.messages.iter().rev().find(|held| held.shown.item == item)?;
        held.wire.attachments.get(index)
    }

    pub fn refresh(&mut self) {
        let shown: Vec<_> = self
            .messages
            .iter()
            .map(|held| translate::message(&held.wire, &self.view))
            .collect();
        let quotes: Vec<_> = self
            .messages
            .iter()
            .map(|held| quoting(shown.iter(), &held.wire.reply_to))
            .collect();
        for ((held, mut shown), reply) in self.messages.iter_mut().zip(shown).zip(quotes) {
            shown.reply = reply;
            held.shown = Arc::new(shown);
        }
        self.settle();
    }

    fn settle(&mut self) {
        let level = |held: &Held| translate::receipt(&held.wire, &self.view);
        let own: Vec<usize> = (0..self.messages.len())
            .filter(|&at| self.messages[at].wire.mine)
            .collect();
        let read = own
            .iter()
            .rev()
            .copied()
            .find(|&at| level(&self.messages[at]) == Receipt::Read);
        let newest = own.last().copied().filter(|&at| Some(at) != read);
        let wanted: Vec<(usize, Receipt)> = own
            .into_iter()
            .map(|at| {
                let shown = Some(at) == read || Some(at) == newest;
                (at, if shown { level(&self.messages[at]) } else { Receipt::None })
            })
            .collect();
        for (at, receipt) in wanted {
            let held = &mut self.messages[at];
            if held.shown.receipt != receipt {
                Arc::make_mut(&mut held.shown).receipt = receipt;
            }
        }
    }

    fn hold(&mut self, wire: &Message) -> Held {
        self.view.take(wire);
        let mut shown = translate::message(wire, &self.view);
        shown.reply = quoting(self.messages.iter().map(|held| &*held.shown), &wire.reply_to);
        Held {
            wire: wire.clone(),
            shown: Arc::new(shown),
        }
    }

    fn put_before(&mut self, older: Vec<Held>) {
        let kept = std::mem::take(&mut self.messages);
        self.messages = older.into_iter().chain(kept).collect();
        self.refresh();
    }

    pub fn prepend(&mut self, page: &[Message]) {
        self.loading = false;
        self.start = page.len() < PAGE;
        if let Some(last) = page.last() {
            self.oldest = Some(last.id.clone());
        }
        let older = page.iter().rev().map(|wire| self.hold(wire)).collect();
        self.put_before(older);
    }

    pub fn prepend_more(&mut self, batch: &[Message], more: bool) {
        self.loading = false;
        self.start = !more;
        let fresh: Vec<&Message> = batch
            .iter()
            .filter(|wire| {
                let item = translate::item(&wire.id);
                !self.messages.iter().any(|held| held.shown.item == item)
            })
            .collect();
        if let Some(last) = fresh.last() {
            self.oldest = Some(last.id.clone());
        }
        let older = fresh.iter().rev().map(|wire| self.hold(wire)).collect();
        self.put_before(older);
    }

    pub fn upsert(&mut self, wire: &Message) {
        let was = self.view.trusts();
        let held = self.hold(wire);
        let item = held.shown.item.clone();
        match self.messages.iter_mut().rev().find(|held| held.shown.item == item) {
            Some(known) => *known = held,
            None => {
                if self.oldest.is_none() {
                    self.oldest = Some(wire.id.clone());
                }
                self.messages.push(held);
            }
        }
        if was != self.view.trusts() {
            self.refresh();
        } else {
            self.settle();
        }
    }

    pub fn toggle_reaction(&mut self, id: &str, key: &str) -> bool {
        let item = translate::item(id);
        let Some(at) = self.messages.iter().rposition(|held| held.shown.item == item) else {
            return false;
        };
        let mut wire = self.messages[at].wire.clone();
        match wire.reactions.iter().position(|reaction| reaction.emoji == key) {
            Some(index) => {
                let senders = &mut wire.reactions[index].senders;
                match senders.iter().position(|sender| sender == "me") {
                    Some(own) => {
                        senders.remove(own);
                        if senders.is_empty() {
                            wire.reactions.remove(index);
                        }
                    }
                    None => senders.push("me".to_owned()),
                }
            }
            None => wire.reactions.push(super::wire::Reaction {
                emoji: key.to_owned(),
                senders: vec!["me".to_owned()],
            }),
        }
        self.upsert(&wire);
        true
    }

    pub fn remove(&mut self, id: &str) -> bool {
        let item = translate::item(id);
        let before = self.messages.len();
        self.messages.retain(|held| held.shown.item != item);
        self.settle();
        self.messages.len() != before
    }
}

fn quoting<'a>(loaded: impl DoubleEndedIterator<Item = &'a ChatMessage>, id: &str) -> Option<selixyyap_model::chat::Reply> {
    if id.is_empty() {
        return None;
    }
    let item = translate::item(id);
    let quoted = loaded.rev().find(|message| message.item == item)?;
    Some(selixyyap_model::chat::Reply {
        author: quoted.author.clone(),
        avatar: quoted.avatar.clone(),
        body: quoted.body.clone(),
        item: Some(item),
        color: None,
        tag: None,
    })
}
