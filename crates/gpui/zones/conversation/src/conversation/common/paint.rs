use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};

use selixyyap_chat::Pictures;
use selixyyap_core::application::AppState;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Paint {
    pictures: u64,
    lists: u64,
    missing: u64,
    tip: u64,
    typing: bool,
}

impl Paint {
    pub(crate) fn of(state: &AppState, pictures: &Pictures) -> Self {
        let hasher = BuildHasherDefault::<DefaultHasher>::default();
        let missing = pictures
            .missing()
            .iter()
            .fold(0, |mixed, url| mixed ^ hasher.hash_one(url));
        let tip = state.reaction_tip().map_or(0, |(tip, _)| {
            hasher.hash_one((&tip.item, &tip.key, &tip.names))
        });
        Self {
            pictures: state.picture_changes,
            lists: state.list_changes,
            missing,
            tip,
            typing: state
                .selected
                .as_ref()
                .and_then(|room| state.typing.get(room))
                .is_some_and(|names| !names.is_empty()),
        }
    }

    pub(crate) fn typing(&self) -> bool {
        self.typing
    }

    pub(crate) fn same_places(&self, other: &Self) -> bool {
        self.lists == other.lists && self.tip == other.tip
    }
}
