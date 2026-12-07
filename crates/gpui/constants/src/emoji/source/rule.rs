use std::{ops::Range, path::Path, sync::Arc};

use super::DiscordEmojis;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EmojiArt {
    Unicode(String),
    Discord(String),
    File(Arc<Path>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundEmoji {
    pub range: Range<usize>,
    pub art: EmojiArt,
}

pub trait EmojiSource: Send + Sync {
    fn find(&self, text: &str, found: &mut Vec<FoundEmoji>);
}

pub fn find_emojis(text: &str, extra: &[Arc<dyn EmojiSource>]) -> Vec<FoundEmoji> {
    let mut found = Vec::new();
    DiscordEmojis.find(text, &mut found);
    for source in extra {
        let mut more = Vec::new();
        source.find(text, &mut more);
        for emoji in more {
            let range = &emoji.range;
            let sound = range.start < range.end && text.get(range.clone()).is_some();
            let free = !found.iter().any(|taken: &FoundEmoji| {
                taken.range.start < range.end && range.start < taken.range.end
            });
            if sound && free {
                found.push(emoji);
            }
        }
    }
    found.sort_by_key(|emoji| emoji.range.start);
    found
}
