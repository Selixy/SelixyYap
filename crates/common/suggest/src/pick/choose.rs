use selixyyap_core::{application::Action, emoji};

use crate::{Dispatcher, Kind, Suggestions};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    None,
    Command,
    Edit { text: String, caret: usize },
}

impl Choice {
    pub fn replacing(text: &str, at: usize, end: usize, inserted: &str) -> Self {
        Self::Edit {
            text: format!("{}{inserted}{}", &text[..at], &text[end..]),
            caret: at + inserted.len(),
        }
    }
}

impl Suggestions {
    pub fn choose(&mut self, to: &mut impl Dispatcher, kind: Kind, text: &str) -> Choice {
        match kind {
            Kind::Commands(count) => self.command(to, count),
            Kind::Mentions(_) => self.mention(to, text),
            Kind::Emoji(_) => self.emoji_choice(text),
        }
    }

    fn command(&mut self, to: &mut impl Dispatcher, count: usize) -> Choice {
        if count == 0 {
            return Choice::None;
        }
        let lit = self.lit(count);
        self.set_index(0);
        to.send(Action::PickCommand(lit));
        Choice::Command
    }

    fn mention(&mut self, to: &mut impl Dispatcher, text: &str) -> Choice {
        let state = &to.app().state;
        let (Some(at), Some((sigil, query))) = (self.mention_at, state.mention_query.clone())
        else {
            return Choice::None;
        };
        let Some(chosen) = self.mentions.get(self.lit(self.mentions.len())).cloned() else {
            return Choice::None;
        };
        let end = at + 1 + query.len();
        if text.get(at..end) != Some(format!("{sigil}{query}").as_str()) {
            return Choice::None;
        }
        self.mention_at = None;
        to.send(Action::MentionQuery(None));
        self.sync_mentions(&to.app().state);
        let inserted = format!("{}{} ", chosen.sigil(), chosen.name);
        Choice::replacing(text, at, end, &inserted)
    }

    fn emoji_choice(&mut self, text: &str) -> Choice {
        let Some((at, name)) = self.emoji_word.take() else {
            return Choice::None;
        };
        let chosen = self.emoji.get(self.lit(self.emoji.len())).cloned();
        self.emoji.clear();
        self.emoji_pictures.clear();
        let end = at + 1 + name.len();
        match chosen {
            Some(chosen) if text.get(at..end) == Some(format!(":{name}").as_str()) => {
                let inserted = format!("{} ", emoji::composer_text(&chosen.key));
                Choice::replacing(text, at, end, &inserted)
            }
            _ => Choice::None,
        }
    }
}
