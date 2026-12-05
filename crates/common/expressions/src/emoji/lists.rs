use std::{
    collections::HashMap,
    hash::{Hash, Hasher},
};

use selixyyap_core::{
    application::Application,
    chat::{CustomEmoji, EmojiSet},
    emoji as names,
};

const FREQUENT_REACTIONS: usize = 16;

pub struct EmojiLists {
    pub query: String,
    pub favorites: Vec<(String, bool)>,
    pub frequent: Vec<(String, bool)>,
    pub sets: Vec<EmojiSet>,
}

impl EmojiLists {
    pub fn of(app: &Application, typed: &str, reacting: bool) -> Self {
        let query = typed.trim().trim_matches(':').to_lowercase();
        let sets = app.emoji_sets();
        let (favorites, frequent) = if query.is_empty() {
            let by_id: HashMap<&str, &CustomEmoji> = sets
                .iter()
                .flat_map(|set| &set.emoji)
                .map(|emoji| (emoji.id.as_str(), emoji))
                .collect();
            let lists = &app.state.discord_emojis;
            let used = if reacting {
                &lists.reactions
            } else {
                &lists.frequent
            };
            let mut frequent = names::discord_keys(used, &by_id);
            for key in app.frequent_reactions(FREQUENT_REACTIONS) {
                if !frequent.iter().any(|(known, _)| *known == key) {
                    frequent.push((key, true));
                }
            }
            (names::discord_keys(&lists.favorites, &by_id), frequent)
        } else {
            Default::default()
        };
        Self {
            query,
            favorites,
            frequent,
            sets,
        }
    }

    pub fn signature(&self) -> u64 {
        let mut hasher = std::hash::DefaultHasher::new();
        self.query.hash(&mut hasher);
        self.favorites.hash(&mut hasher);
        self.frequent.hash(&mut hasher);
        for set in &self.sets {
            set.id.hash(&mut hasher);
            set.icon.hash(&mut hasher);
            for emoji in &set.emoji {
                (&emoji.id, emoji.usable).hash(&mut hasher);
            }
        }
        hasher.finish()
    }
}
