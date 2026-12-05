use std::{cell::RefCell, rc::Rc};

use gpui::{Bounds, FocusHandle, Pixels, SharedString};

use crate::select::model::{Block, BlockKey, Copying, Flow, State};

#[derive(Clone)]
pub struct Selection {
    pub(crate) state: Rc<RefCell<State>>,
}

impl Selection {
    pub fn new(focus: FocusHandle) -> Self {
        Self {
            state: Rc::new(RefCell::new(State::new(focus))),
        }
    }

    pub fn focus_handle(&self) -> FocusHandle {
        self.state.borrow().focus.clone()
    }

    pub fn set_order(&self, items: impl Iterator<Item = SharedString>) {
        let mut state = self.state.borrow_mut();
        state.order = items.collect();
        let ranks = state
            .order
            .iter()
            .enumerate()
            .map(|(rank, item)| (item.clone(), rank))
            .collect();
        state.ranks = ranks;
    }

    pub fn set_copy(&self, provider: Copying) {
        self.state.borrow_mut().provider = Some(provider);
    }

    pub fn register(&self, key: BlockKey, bounds: Bounds<Pixels>, flow: Rc<dyn Flow>) {
        self.state
            .borrow_mut()
            .blocks
            .push(Block { key, bounds, flow });
    }
}
