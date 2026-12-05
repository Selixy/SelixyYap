use selixyyap_core::{application::Action, emoji::Found, mention};

use super::{Dispatcher, MentionsFrom};

#[derive(Default)]
pub struct Suggestions {
    pub mention_at: Option<usize>,
    pub mention_dismissed: Option<usize>,
    pub emoji_word: Option<(usize, String)>,
    pub emoji_dismissed: Option<usize>,
    pub emoji: Vec<Found>,
    pub emoji_pictures: Vec<Option<String>>,
    pub mentions: Vec<mention::Candidate>,
    pub(super) mentions_for: Option<MentionsFrom>,
    pub index: usize,
}

impl Suggestions {
    pub fn step(&mut self, step: i32, count: usize) {
        if count == 0 {
            return;
        }
        let count = count as i64;
        self.index = (self.lit(count as usize) as i64 + step as i64).rem_euclid(count) as usize;
    }

    pub fn set_index(&mut self, index: usize) {
        self.index = index;
    }

    pub fn forget_dismissed(&mut self) {
        self.mention_dismissed = None;
        self.emoji_dismissed = None;
    }

    pub fn clear(&mut self, to: &mut impl Dispatcher) {
        self.mention_at = None;
        self.mentions.clear();
        self.mentions_for = None;
        self.emoji_word = None;
        self.emoji.clear();
        self.emoji_pictures.clear();
        if to.app().state.mention_query.is_some() {
            to.send(Action::MentionQuery(None));
        }
    }

    pub fn lit(&self, count: usize) -> usize {
        if count == 0 { 0 } else { self.index % count }
    }
}
