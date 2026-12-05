use selixyyap_core::{application::Application, emoji};

use super::Caret;
use crate::Suggestions;

const EMOJI_SUGGESTIONS: usize = 10;

impl Suggestions {
    pub(super) fn emoji_moved(&mut self, app: &Application, caret: &Caret<'_>) {
        let word = emoji::query(caret.text, caret.at);
        if word.is_none() {
            self.emoji_dismissed = None;
        }
        let word = word
            .filter(|(at, _)| self.emoji_dismissed != Some(*at))
            .map(|(at, name)| (at, name.to_owned()));
        if self.emoji_word != word {
            self.index = 0;
            self.emoji.clear();
            self.emoji_pictures.clear();
            if let Some((_, name)) = &word {
                self.fill_emoji(app, name, caret.drawn);
            }
            self.emoji_word = word;
        }
    }

    fn fill_emoji(&mut self, app: &Application, name: &str, drawn: fn(&str) -> bool) {
        let sets = app.usable_emoji();
        self.emoji = emoji::suggestions(name, &sets, drawn, EMOJI_SUGGESTIONS);
        self.emoji_pictures = self
            .emoji
            .iter()
            .map(|found| {
                let (_, id) = found.key.split_once(':')?;
                sets.iter()
                    .flat_map(|set| &set.emoji)
                    .find(|emoji| emoji.id == id)
                    .map(|emoji| emoji.picture.clone())
            })
            .collect();
    }
}
