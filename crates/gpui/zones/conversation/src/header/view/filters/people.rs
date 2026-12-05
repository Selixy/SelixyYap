use gpui::{AnyElement, App, Entity};
use selixyyap_core::chat::ChatMember;
use selixyyap_gpui_kit::TextInput;

use super::{FROM, rows::user_row};

const USER_ROWS: usize = 10;

pub(super) fn from_query(text: &str) -> Option<&str> {
    let query = text.strip_prefix(FROM)?;
    (!query.contains(char::is_whitespace)).then_some(query)
}

fn matches(member: &ChatMember, query: &str) -> bool {
    member.name.to_lowercase().contains(query)
        || member
            .username
            .as_deref()
            .is_some_and(|login| login.to_lowercase().contains(query))
}

pub(super) fn user_rows(
    members: &[ChatMember],
    query: &str,
    search: &Entity<TextInput>,
    cx: &App,
) -> Vec<AnyElement> {
    let query = query.to_lowercase();
    members
        .iter()
        .filter(|member| matches(member, &query))
        .take(USER_ROWS)
        .enumerate()
        .map(|(index, member)| user_row(index, member, search, cx))
        .collect()
}
