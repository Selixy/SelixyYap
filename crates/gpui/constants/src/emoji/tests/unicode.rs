use super::unicode_of;

#[test]
fn finds_a_name_between_brackets() {
    assert_eq!(unicode_of("『🥷』censurland"), ["🥷"]);
    assert_eq!(unicode_of("『⛔』staffula!"), ["⛔"]);
}

#[test]
fn keeps_text_symbols_with_their_picture() {
    assert_eq!(unicode_of("♟"), ["♟"]);
    assert_eq!(unicode_of("🃏"), ["🃏"]);
    assert_eq!(unicode_of("✨x"), ["✨"]);
}

#[test]
fn keeps_sequences_whole() {
    for emoji in ["👨‍👩‍👧", "🇫🇷", "👍🏽", "❤️", "1️⃣"] {
        assert_eq!(unicode_of(emoji), [emoji]);
    }
}

#[test]
fn leaves_plain_text_alone() {
    assert!(unicode_of("abc 123 # <3").is_empty());
}
