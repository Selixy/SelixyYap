use std::{path::Path, sync::Arc};

use crate::emoji::{EmojiArt, EmojiSource, FoundEmoji, ListedEmojis, find_emojis};

fn kappa() -> Arc<dyn EmojiSource> {
    let file: Arc<Path> = Arc::from(Path::new("kappa.png"));
    Arc::new(ListedEmojis::new([
        (":kappa:".to_owned(), file.clone()),
        ("✨".to_owned(), file),
    ]))
}

#[test]
fn adds_the_emoji_of_another_source_in_order() {
    let found = find_emojis("🎉 :kappa: !", &[kappa()]);
    assert_eq!(found.len(), 2);
    assert_eq!(found[1].range, 5..12);
    assert!(matches!(found[1].art, EmojiArt::File(_)));
}

#[test]
fn keeps_discord_first_on_the_same_words() {
    let found = find_emojis("✨", &[kappa()]);
    assert_eq!(found.len(), 1);
    assert!(matches!(found[0].art, EmojiArt::Unicode(_)));
}

#[test]
fn drops_a_range_that_cuts_a_character() {
    struct Broken;
    impl EmojiSource for Broken {
        fn find(&self, _text: &str, found: &mut Vec<FoundEmoji>) {
            found.push(FoundEmoji {
                range: 1..9,
                art: EmojiArt::Discord("1".to_owned()),
            });
        }
    }
    assert!(find_emojis("éa", &[Arc::new(Broken)]).is_empty());
}
