use crate::{words::find, files};

fn found(text: &str) -> Vec<&str> {
    find(text).into_iter().map(|word| word.text).collect()
}

#[test]
fn plain_words_and_their_joiners() {
    assert_eq!(
        found("Salut, aujourd\u{2019}hui c'est le porte-monnaie!"),
        ["Salut", "aujourd\u{2019}hui", "c'est", "le", "porte-monnaie"]
    );
}

#[test]
fn markup_code_numbers_and_acronyms_are_left_alone() {
    assert_eq!(
        found("go https://x.fr/x <@123> :smile: @bob #general /giphy `un blok` 3rd HTML mot_cle ok"),
        ["go", "ok"]
    );
}

#[test]
fn stems_name_their_language() {
    assert_eq!(files::language_of("fr_FR"), Some("fr"));
    assert_eq!(files::language_of("hyph_fr"), None);
}
