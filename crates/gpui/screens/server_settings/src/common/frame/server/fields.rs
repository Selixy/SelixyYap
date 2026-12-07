use selixyyap_core::application::{Application, SettingsPage};

use crate::{
    common::Want,
    pages::{
        ban_fields, expression_fields, members_fields, ownership_fields, profile_fields, template_fields,
        roles_fields,
    },
};

pub(crate) fn server_fields(app: &Application) -> Vec<Want> {
    let mut wants = page_fields(app);
    let core = app.state.server_settings.as_ref();
    wants.extend(ownership_fields(
        core.and_then(|core| core.ownership.as_ref()),
    ));
    wants
}

fn page_fields(app: &Application) -> Vec<Want> {
    match app
        .state
        .server_settings
        .as_ref()
        .and_then(|core| core.page.as_ref())
    {
        Some(SettingsPage::Profile(page)) => profile_fields(page),
        Some(SettingsPage::Template(page)) => template_fields(page),
        Some(SettingsPage::Bans(page)) => ban_fields(page),
        Some(SettingsPage::Members(_)) => members_fields(),
        Some(SettingsPage::Roles(page)) => roles_fields(app, page),
        Some(page @ (SettingsPage::Emoji(_) | SettingsPage::Stickers(_))) => {
            expression_fields(page)
        }
        _ => Vec::new(),
    }
}
