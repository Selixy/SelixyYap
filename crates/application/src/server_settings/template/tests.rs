use selixyyap_model::{chat::ServerSettingsChange, template::ServerTemplate};

use super::TemplatePage;
use crate::SettingsText;

#[test]
fn a_new_template_needs_two_letters_and_has_nothing_to_save() {
    let mut page = TemplatePage::new(None);
    page.write(SettingsText::Name, " a ".into());
    assert!(!page.named());
    page.write(SettingsText::Name, "ab".into());
    assert!(page.named());
    assert!(page.change().is_none());
}

#[test]
fn an_existing_template_saves_what_was_rewritten() {
    let mut page = TemplatePage::new(Some(ServerTemplate {
        code: "abc".into(),
        name: "Club".into(),
        description: String::new(),
        dirty: false,
        updated: 0,
    }));
    assert!(page.change().is_none());
    page.write(SettingsText::Description, "d".repeat(200));
    let Some(ServerSettingsChange::Template { description, .. }) = page.change() else {
        panic!("a change");
    };
    assert_eq!(description.len(), 120);
}
