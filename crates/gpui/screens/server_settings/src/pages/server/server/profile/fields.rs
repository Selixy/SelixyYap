use selixyyap_core::application::{Action, ProfilePage, SettingsText};

use crate::common::Want;

pub(crate) const NAME: &str = "server-name";

pub(crate) fn profile_fields(page: &ProfilePage) -> Vec<Want> {
    let name = Want::new(NAME, page.name.clone(), |screen, _, text, cx| {
        let field = SettingsText::Name;
        screen.dispatch(Action::WriteServerSetting { field, text }, cx);
    });
    vec![name]
}
