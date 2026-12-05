use gpui::AnyElement;
use selixyyap_core::application::{RoleTab, RolesPage, ServerSettings};

use super::confirm::confirm_dialog;
use crate::{
    common::Ui,
    pages::server::people::roles::{add_dialog, role_editor, roles_list},
};

pub(crate) fn roles_page(ui: Ui<'_>, core: &ServerSettings, page: &RolesPage) -> AnyElement {
    let rules = ui.app.role_rules(&core.server);
    match (&page.open, page.open_role()) {
        (Some(_), Some(role)) => role_editor(ui, core, page, (role, &rules)),
        _ => roles_list(ui, core, page, &rules),
    }
}

pub(crate) fn roles_filled(page: &RolesPage) -> bool {
    page.open_role().is_some()
        && page
            .open
            .as_ref()
            .is_some_and(|draft| draft.tab != RoleTab::Display)
}

pub(crate) fn roles_dialogs(ui: Ui<'_>, page: &RolesPage) -> Vec<AnyElement> {
    let mut layers = Vec::new();
    layers.extend(confirm_dialog(ui, page));
    layers.extend(add_dialog(ui, page));
    layers
}
