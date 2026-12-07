mod allocations;
mod sources;
mod status;
mod unicode;

use crate::emoji::{EmojiArt, FoundEmoji, find_emojis};

fn shown(text: &str) -> Vec<(&str, FoundEmoji)> {
    find_emojis(text, &[])
        .into_iter()
        .map(|found| (&text[found.range.clone()], found))
        .collect()
}

fn unicode_of(text: &str) -> Vec<&str> {
    shown(text)
        .into_iter()
        .filter(|(_, found)| matches!(found.art, EmojiArt::Unicode(_)))
        .map(|(words, _)| words)
        .collect()
}
