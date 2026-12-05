use super::split::{Piece, pieces};

#[test]
fn splits_names_between_brackets() {
    let found = pieces("『🥷』censurland");
    assert_eq!(
        found,
        [
            Piece::Words("『"),
            Piece::Emoji("🥷"),
            Piece::Words("』censurland"),
        ]
    );
}

#[test]
fn keeps_text_symbols_with_their_picture() {
    assert_eq!(pieces("♟"), [Piece::Emoji("♟")]);
    assert_eq!(pieces("🃏"), [Piece::Emoji("🃏")]);
    assert_eq!(pieces("✨x"), [Piece::Emoji("✨"), Piece::Words("x")]);
}

#[test]
fn keeps_sequences_whole() {
    assert_eq!(pieces("👨‍👩‍👧"), [Piece::Emoji("👨‍👩‍👧")]);
    assert_eq!(pieces("🇫🇷"), [Piece::Emoji("🇫🇷")]);
    assert_eq!(pieces("👍🏽"), [Piece::Emoji("👍🏽")]);
    assert_eq!(pieces("❤️"), [Piece::Emoji("❤️")]);
    assert_eq!(pieces("1️⃣"), [Piece::Emoji("1️⃣")]);
}

#[test]
fn leaves_plain_text_alone() {
    assert_eq!(pieces("abc 123"), [Piece::Words("abc 123")]);
}

#[test]
fn splits_custom_emoji_out_of_a_status() {
    assert_eq!(
        pieces("a <:pog:5> b"),
        [
            Piece::Words("a "),
            Piece::Custom {
                name: "pog",
                id: "5"
            },
            Piece::Words(" b"),
        ]
    );
    assert_eq!(
        pieces("<a:party_1:6>"),
        [Piece::Custom {
            name: "party_1",
            id: "6"
        }]
    );
    assert_eq!(pieces("<3 you"), [Piece::Words("<3 you")]);
    assert_eq!(pieces("<:x:y>"), [Piece::Words("<:x:y>")]);
}
