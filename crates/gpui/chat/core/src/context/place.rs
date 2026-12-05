use std::{cell::Cell, rc::Rc};

use gpui::SharedString;

use super::ChatContext;
use crate::select::{BlockKey, Selection};

pub struct Place {
    select: Selection,
    owner: SharedString,
    next: Cell<u32>,
}

#[derive(Clone)]
pub struct Slot {
    pub select: Selection,
    pub owner: SharedString,
    pub slot: u32,
}

impl Slot {
    pub fn key(&self, part: usize) -> BlockKey {
        BlockKey {
            owner: self.owner.clone(),
            slot: self.slot,
            part: part as u32,
        }
    }
}

impl ChatContext {
    pub fn selectable(mut self, select: Selection) -> Self {
        self.select = Some(select);
        self
    }

    pub fn enter_message(&mut self, owner: SharedString) {
        self.place = self.select.clone().map(|select| {
            Rc::new(Place {
                select,
                owner,
                next: Cell::new(0),
            })
        });
    }

    pub fn heading_selected(&self) -> bool {
        self.place
            .as_ref()
            .is_some_and(|place| place.select.heading_selected(&place.owner))
    }

    pub fn slot(&self) -> Option<Slot> {
        let place = self.place.as_ref()?;
        let slot = place.next.get();
        place.next.set(slot + 1);
        Some(Slot {
            select: place.select.clone(),
            owner: place.owner.clone(),
            slot,
        })
    }
}
