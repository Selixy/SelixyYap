use super::sentence_case;

#[test]
fn capitals_become_a_sentence() {
    assert_eq!(sentence_case("PINNED CHANNELS"), "Pinned channels");
    assert_eq!(sentence_case("ÉQUIPE"), "Équipe");
}

#[test]
fn words_with_small_letters_stay_as_written() {
    assert_eq!(sentence_case("Voice Channels"), "Voice Channels");
    assert_eq!(sentence_case(""), "");
}
