use gpui::TestAppContext;

use crate::composer::state::tests::support::{FRENCH, Writing, writing};

const ENGLISH: &str = "the\nunderstand\nuntil\nunder\nbonus\n";
const SHORT: &str = "est\nune\nun\nbonjour\nbonne\n";

fn named(field: &Writing<'_>) -> Option<String> {
    let composer = &field.composer;
    field.cx.read(|cx| composer.read(cx).words.read(cx).named())
}

#[gpui::test]
fn alt_left_and_right_change_the_language_and_name_it(cx: &mut TestAppContext) {
    let mut field = writing(cx, Some(true), &[("en", ENGLISH), ("fr", SHORT)]);
    field.write("bon");
    assert_eq!(named(&field).as_deref(), Some("EN \u{b7} FR"));
    field.press("alt-right");
    assert_eq!(named(&field).as_deref(), Some("EN"));
    assert_eq!(field.words(), ["bonus"]);
    field.press("alt-right");
    assert_eq!(field.words(), ["bonjour", "bonne"]);
    field.press("alt-left");
    assert_eq!(field.words(), ["bonus"], "back to English");
    field.press("alt-left");
    assert_eq!(field.words(), ["bonus", "bonjour", "bonne"], "round to all");
}

#[gpui::test]
fn the_sentences_language_comes_first(cx: &mut TestAppContext) {
    let mut field = writing(cx, Some(true), &[("en", ENGLISH), ("fr", SHORT)]);
    field.write("c'est un");
    assert_eq!(field.words()[0], "une");
}

#[gpui::test]
fn one_language_is_not_named(cx: &mut TestAppContext) {
    let mut field = writing(cx, Some(true), &[("fr", FRENCH)]);
    field.write("bon");
    assert_eq!(named(&field), None);
}

#[gpui::test]
fn the_rows_are_tight_and_the_bubble_starts_where_the_word_does(cx: &mut TestAppContext) {
    let mut field = writing(cx, Some(true), &[("fr", FRENCH)]);
    field.write("bon");
    let first = field.cx.debug_bounds("word-0").expect("the first row");
    let second = field.cx.debug_bounds("word-1").expect("the second row");
    assert_eq!(first.size.height, gpui::px(26.0));
    assert_eq!(second.origin.y, first.origin.y + first.size.height);
    field.write("jour bon");
    let moved = field.cx.debug_bounds("word-0").expect("the bubble again");
    assert!(moved.origin.x > first.origin.x + gpui::px(20.0));
}
