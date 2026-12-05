use std::{
    hash::{Hash, Hasher},
    sync::Arc,
};

use selixyyap_core::{
    application::AppState,
    chat::{ChatMember, ChatMessage},
};

use super::Suggestions;

pub(super) struct MentionsFrom {
    query: Option<(char, String)>,
    selected: Option<String>,
    members: Option<Arc<Vec<ChatMember>>>,
    messages: Arc<Vec<Arc<ChatMessage>>>,
    found: u64,
}

impl MentionsFrom {
    fn of(state: &AppState) -> Self {
        let mut found = std::hash::DefaultHasher::new();
        for member in &state.found_members {
            (&member.id, &member.name, &member.avatar).hash(&mut found);
        }
        for group in &state.mention_groups {
            (&group.name, &group.mention).hash(&mut found);
        }
        Self {
            query: state.mention_query.clone(),
            selected: state.selected.clone(),
            members: state
                .members
                .as_ref()
                .and_then(|members| members.as_ref().ok())
                .cloned(),
            messages: state.messages.clone(),
            found: found.finish(),
        }
    }

    fn same(&self, other: &Self) -> bool {
        self.query == other.query
            && self.selected == other.selected
            && self.found == other.found
            && Arc::ptr_eq(&self.messages, &other.messages)
            && match (&self.members, &other.members) {
                (Some(this), Some(that)) => Arc::ptr_eq(this, that),
                (None, None) => true,
                _ => false,
            }
    }
}

impl Suggestions {
    pub fn sync_mentions(&mut self, state: &AppState) {
        if self.mention_at.is_none() || state.mention_query.is_none() {
            self.mentions.clear();
            self.mentions_for = None;
            return;
        }
        let from = MentionsFrom::of(state);
        if self
            .mentions_for
            .as_ref()
            .is_some_and(|known| known.same(&from))
        {
            return;
        }
        self.mentions = state.mention_suggestions();
        self.mentions_for = Some(from);
    }
}
