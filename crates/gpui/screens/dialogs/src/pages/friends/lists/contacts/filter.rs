use std::cmp::Ordering;

use selixyyap_core::chat::{Friend, Presence};

fn lower(name: &str) -> impl Iterator<Item = char> + '_ {
    name.chars().flat_map(char::to_lowercase)
}

pub(super) fn same_name(a: &Friend, b: &Friend) -> Ordering {
    lower(&a.name).cmp(lower(&b.name))
}

pub(super) fn matches(friend: &Friend, query: &str, online_only: bool) -> bool {
    let named = query.is_empty()
        || friend.name.to_lowercase().contains(query)
        || friend
            .nickname
            .as_deref()
            .is_some_and(|nickname| nickname.to_lowercase().contains(query));
    let shown = !online_only || friend.presence.is_some_and(|p| p != Presence::Offline);
    named && shown
}
