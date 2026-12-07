use super::shown;
use crate::emoji::{EmojiArt, only_emoji};

#[test]
fn finds_custom_emoji_in_a_status() {
    let found = shown("a <:pog:5> b <a:party_1:6>");
    let arts: Vec<_> = found
        .iter()
        .map(|(words, found)| (*words, &found.art))
        .collect();
    assert_eq!(
        arts,
        [
            ("<:pog:5>", &EmojiArt::Discord("5".to_owned())),
            ("<a:party_1:6>", &EmojiArt::Discord("6".to_owned())),
        ]
    );
    assert!(shown("<3 you <:x:y>").is_empty());
}

#[test]
fn tells_a_status_made_of_emoji_alone() {
    assert!(only_emoji("<:pog:5>"));
    assert!(only_emoji("✨ <a:party_1:6>"));
    assert!(!only_emoji("<:pog:5> salut"));
    assert!(!only_emoji("salut ✨"));
    assert!(!only_emoji(""));
}
