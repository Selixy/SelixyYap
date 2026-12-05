use selixyyap_core::application::Action;

use crate::{Dispatcher, Kind, Suggestions, close_command};

impl Suggestions {
    pub fn dismiss(&mut self, to: &mut impl Dispatcher, kind: Kind) -> bool {
        match kind {
            Kind::Commands(_) => close_command(to, false),
            Kind::Mentions(_) => {
                self.mention_dismissed = self.mention_at.take();
                to.send(Action::MentionQuery(None));
                self.sync_mentions(&to.app().state);
                true
            }
            Kind::Emoji(_) => {
                self.emoji_dismissed = self.emoji_word.take().map(|(at, _)| at);
                self.emoji.clear();
                self.emoji_pictures.clear();
                true
            }
        }
    }
}
