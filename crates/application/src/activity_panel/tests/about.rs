use super::super::*;
use super::common::in_a_channel;

#[test]
fn the_activity_explanation_opens_and_closes() {
    let mut app = in_a_channel();
    assert!(!app.state.activity_about);
    app.dispatch(Action::ActivityAbout(true));
    assert!(app.state.activity_about);
    app.dispatch(Action::ActivityAbout(false));
    assert!(!app.state.activity_about);
}

#[test]
fn the_privacy_link_closes_the_explanation_and_asks_for_its_settings_page() {
    let mut app = in_a_channel();
    app.dispatch(Action::ActivityAbout(true));
    let page = Some(crate::UserSettingsPage::ActivityPrivacy);
    app.dispatch(Action::ShowUserSettingsPage(page));
    assert!(!app.state.activity_about);
    assert_eq!(app.state.user_settings_page, page);
    app.dispatch(Action::ShowUserSettingsPage(None));
    assert_eq!(app.state.user_settings_page, None);
}
