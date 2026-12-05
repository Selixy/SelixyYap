use std::{rc::Rc, sync::Arc};

use selixyyap_core::chat::ChatMessage;

use super::{Entry, Heading};

pub struct Change {
    pub kept: usize,
    pub before: usize,
    pub after: usize,
}

#[derive(Default)]
pub struct Feed {
    entries: Rc<Vec<Entry>>,
}

impl Feed {
    pub fn entries(&self) -> Rc<Vec<Entry>> {
        self.entries.clone()
    }

    pub fn clear(&mut self) {
        self.entries = Rc::default();
    }

    pub fn follow<'a>(
        &mut self,
        found: impl ExactSizeIterator<Item = (&'a ChatMessage, Option<Heading>)> + Clone,
    ) -> Option<Change> {
        let (before, after) = (self.entries.len(), found.len());
        let kept = self
            .entries
            .iter()
            .zip(found.clone())
            .take_while(|(entry, (message, heading))| {
                *entry.message == **message && entry.heading == *heading
            })
            .count();
        if kept == before && kept == after {
            return None;
        }
        let entries = found
            .enumerate()
            .map(|(index, (message, heading))| Entry {
                message: match self.entries.get(index) {
                    Some(entry) if index < kept => entry.message.clone(),
                    _ => Arc::new(message.clone()),
                },
                heading,
            })
            .collect();
        self.entries = Rc::new(entries);
        Some(Change {
            kept,
            before,
            after,
        })
    }
}
