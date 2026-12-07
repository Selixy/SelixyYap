use gpui::TestAppContext;

use crate::composer::state::tests::support::{FRENCH, writing};

#[gpui::test]
fn the_next_word_is_proposed_after_a_space_from_the_messages_sent(cx: &mut TestAppContext) {
    let mut field = writing(cx, Some(true), &[("fr", FRENCH)]);
    field.write("je mange une pomme. je mange une poire. je mange du pain");
    field.press("enter");
    field.write("je mange ");
    assert_eq!(field.words()[0], "une");
    field.press("tab");
    assert_eq!(field.text(), "je mange une ");
}

#[gpui::test]
fn sending_closes_the_bubble_and_teaches_the_words(cx: &mut TestAppContext) {
    let mut field = writing(cx, Some(true), &[("fr", FRENCH)]);
    field.write("le Selixy aime les enfe");
    field.press("enter");
    assert_eq!(field.text(), "", "Enter sends, it takes no word");
    assert!(field.words().is_empty());
    field.write("Sel");
    assert_eq!(field.words()[0], "Selixy");
}

#[gpui::test]
fn the_emoji_list_goes_before_the_words_and_takes_tab(cx: &mut TestAppContext) {
    let mut field = writing(cx, Some(true), &[("fr", FRENCH)]);
    field.write(":smile");
    field.press("tab");
    assert_ne!(field.text(), ":smile", "the list took the key");
    assert!(field.words().is_empty());
}

#[gpui::test]
fn without_a_plugin_the_field_is_left_as_it_was(cx: &mut TestAppContext) {
    let mut field = writing(cx, None, &[("fr", FRENCH)]);
    field.write("salut les enfe");
    field.press("alt-down");
    field.press("tab");
    assert_eq!(field.text(), "salut les enfe\t", "Tab is the field's own");
    assert!(field.words().is_empty());
    assert!(!field.listening());
}

#[gpui::test]
fn a_plugin_switched_off_is_stopped_and_no_longer_listens(cx: &mut TestAppContext) {
    let mut field = writing(cx, Some(true), &[("fr", FRENCH)]);
    field.write("salut les enfe");
    assert!(!field.words().is_empty());
    field.switch_off();
    assert!(field.words().is_empty());
    assert!(!field.listening());
    let session = field.session.clone();
    let running = field
        .cx
        .read(|cx| session.read(cx).words().lock().running());
    assert!(!running);
}
