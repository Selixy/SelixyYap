use super::{EmojiArt, EmojiSource, FoundEmoji, scan::scan};

pub struct DiscordEmojis;

impl EmojiSource for DiscordEmojis {
    fn find(&self, text: &str, found: &mut Vec<FoundEmoji>) {
        scan(text, |range, custom| {
            let art = match custom {
                Some(id) => EmojiArt::Discord(id.to_owned()),
                None => EmojiArt::Unicode(text[range.clone()].to_owned()),
            };
            found.push(FoundEmoji { range, art });
        });
    }
}

pub fn only_emoji(text: &str) -> bool {
    let text = text.trim();
    let (mut end, mut alone) = (0, true);
    scan(text, |range, _| {
        alone &= text[end..range.start].trim().is_empty();
        end = range.end;
    });
    alone && end > 0 && end == text.len()
}
