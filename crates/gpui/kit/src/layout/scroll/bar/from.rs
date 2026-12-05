use gpui::{ListState, ScrollHandle, UniformListScrollHandle};

use super::ScrollSource;

impl From<ScrollHandle> for ScrollSource {
    fn from(handle: ScrollHandle) -> Self {
        Self::Handle(handle)
    }
}

impl From<ListState> for ScrollSource {
    fn from(list: ListState) -> Self {
        Self::List(list)
    }
}

impl From<UniformListScrollHandle> for ScrollSource {
    fn from(handle: UniformListScrollHandle) -> Self {
        Self::Handle(handle.0.borrow().base_handle.clone())
    }
}
