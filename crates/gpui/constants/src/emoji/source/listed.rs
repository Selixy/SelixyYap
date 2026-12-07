use std::{path::Path, sync::Arc};

use super::{EmojiArt, EmojiSource, FoundEmoji};

pub struct ListedEmojis {
    entries: Vec<(String, Arc<Path>)>,
}

impl ListedEmojis {
    pub fn new(entries: impl IntoIterator<Item = (String, Arc<Path>)>) -> Self {
        let mut entries: Vec<_> = entries
            .into_iter()
            .filter(|(code, _)| !code.is_empty())
            .collect();
        entries.sort_by_key(|(code, _)| std::cmp::Reverse(code.len()));
        Self { entries }
    }
}

impl EmojiSource for ListedEmojis {
    fn find(&self, text: &str, found: &mut Vec<FoundEmoji>) {
        let mut at = 0;
        while let Some(next) = text[at..].chars().next() {
            let rest = &text[at..];
            let hit = self
                .entries
                .iter()
                .find(|(code, _)| rest.starts_with(code.as_str()));
            let Some((code, file)) = hit else {
                at += next.len_utf8();
                continue;
            };
            found.push(FoundEmoji {
                range: at..at + code.len(),
                art: EmojiArt::File(file.clone()),
            });
            at += code.len();
        }
    }
}
