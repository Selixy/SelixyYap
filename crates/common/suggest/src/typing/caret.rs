use selixyyap_core::{application::Action, mention};

use crate::{Dispatcher, Suggestions};

pub struct Caret<'a> {
    pub text: &'a str,
    pub at: usize,
    pub commanding: bool,
    pub drawn: fn(&str) -> bool,
}

impl Suggestions {
    pub fn moved(&mut self, to: &mut impl Dispatcher, caret: &Caret<'_>) {
        self.emoji_moved(to.app(), caret);
        self.mention_moved(to, caret);
        self.sync_mentions(&to.app().state);
    }

    fn mention_moved(&mut self, to: &mut impl Dispatcher, caret: &Caret<'_>) {
        let found = mention::query(caret.text, caret.at).filter(|_| !caret.commanding);
        if found.is_none() {
            self.mention_dismissed = None;
        }
        let found = found.filter(|(at, ..)| self.mention_dismissed != Some(*at));
        self.mention_at = found.map(|(at, ..)| at);
        let query = found.map(|(_, sigil, query)| (sigil, query.to_owned()));
        if to.app().state.mention_query != query {
            self.index = 0;
            to.send(Action::MentionQuery(query));
        }
    }
}
