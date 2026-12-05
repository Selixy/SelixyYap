use std::rc::Rc;

use gpui::{ListAlignment, ListState, px};

const OVERDRAW: f32 = 200.0;

pub(crate) struct Rows<T> {
    items: Rc<Vec<T>>,
    state: ListState,
}

impl<T: PartialEq> Rows<T> {
    pub(crate) fn new() -> Self {
        Self {
            items: Rc::default(),
            state: ListState::new(0, ListAlignment::Top, px(OVERDRAW)),
        }
    }

    pub(crate) fn replace(&mut self, next: Vec<T>, same_slot: impl Fn(&T, &T) -> bool) {
        if *self.items == next {
            return;
        }
        let old = &self.items;
        let shortest = old.len().min(next.len());
        let start = old
            .iter()
            .zip(&next)
            .take_while(|(old, new)| same_slot(old, new))
            .count();
        let end = old
            .iter()
            .rev()
            .zip(next.iter().rev())
            .take(shortest - start)
            .take_while(|(old, new)| same_slot(old, new))
            .count();
        if start + end < old.len() || old.len() != next.len() {
            self.state
                .splice(start..old.len() - end, next.len() - start - end);
        }
        self.items = Rc::new(next);
    }

    pub(crate) fn clear(&mut self) {
        self.state.reset(0);
        self.items = Rc::default();
    }

    pub(crate) fn shared(&self) -> (Rc<Vec<T>>, ListState) {
        (self.items.clone(), self.state.clone())
    }
}
