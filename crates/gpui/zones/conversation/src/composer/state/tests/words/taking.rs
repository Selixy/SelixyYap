use gpui::TestAppContext;

use crate::composer::state::tests::support::{FRENCH, writing};

#[gpui::test]
fn tab_takes_the_proposed_word_whole_and_closes_the_bubble(cx: &mut TestAppContext) {
    let mut field = writing(cx, Some(true), &[("fr", FRENCH)]);
    field.write("salut les enfe");
    assert_eq!(field.words()[0], "enfants");
    field.press("tab");
    assert_eq!(field.text(), "salut les enfants ");
    assert!(field.words().is_empty(), "closed once taken");
}

#[gpui::test]
fn a_word_with_wrong_letters_is_replaced_whole(cx: &mut TestAppContext) {
    let mut field = writing(cx, Some(true), &[("fr", FRENCH)]);
    field.write("une ortograp");
    field.press("tab");
    assert_eq!(field.text(), "une orthographe ");
}

#[gpui::test]
fn alt_down_and_up_go_round_at_most_three_words(cx: &mut TestAppContext) {
    let mut field = writing(cx, Some(true), &[("fr", FRENCH)]);
    field.write("bon");
    let words = field.words();
    assert_eq!(words.len(), 3);
    field.press("alt-down alt-up alt-up tab");
    assert_eq!(field.text(), format!("{} ", words[2]));
}

#[gpui::test]
fn the_arrows_alone_keep_their_own_work(cx: &mut TestAppContext) {
    let mut field = writing(cx, Some(true), &[("fr", FRENCH)]);
    field.write("bon");
    let words = field.words();
    field.press("down up tab");
    assert_eq!(field.text(), format!("{} ", words[0]));
}

#[gpui::test]
fn escape_closes_the_bubble_until_the_word_changes(cx: &mut TestAppContext) {
    let mut field = writing(cx, Some(true), &[("fr", FRENCH)]);
    field.write("bon");
    field.press("escape");
    assert!(field.words().is_empty());
    assert_eq!(field.text(), "bon");
    field.write("j");
    assert!(!field.words().is_empty(), "back with the next letter");
}
