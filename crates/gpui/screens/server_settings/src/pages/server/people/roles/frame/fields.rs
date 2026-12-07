use gpui::{App, ClickEvent, Window};
use selixyyap_core::{
    application::{Action, Application, RoleDraft, RoleInput, RoleTab, RolesPage},
    chat::RoleDetail,
    i18n::tr,
};
use selixyyap_server_settings::role_colour;

use super::typed::{candidates, member_search, name, permission_search, search};
use crate::{
    common::{Ui, Want},
    pages::server::people::roles::{submit_emoji, submit_hex, typed_emoji, typed_hex},
};

pub(crate) const SEARCH: &str = "roles-search";
pub(crate) const NAME: &str = "role-name";
pub(crate) const HEX: &str = "role-hex";
pub(crate) const EMOJI: &str = "role-emoji";
pub(crate) const PERMISSION_SEARCH: &str = "role-permission-search";
pub(crate) const MEMBER_SEARCH: &str = "role-member-search";
pub(crate) const CANDIDATES: &str = "role-candidates";

pub(crate) fn send_role(
    ui: Ui<'_>,
    input: RoleInput,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    ui.handle.send(move || Action::Roles(input.clone()))
}

fn display_wants(draft: &RoleDraft, usable: bool, icon: bool) -> Vec<Want> {
    let mut wants = Vec::new();
    if usable {
        wants.push(Want::new(NAME, draft.name.clone(), name));
        let mut hex = Want::new(HEX, format!("#{:06x}", role_colour(draft.color)), typed_hex)
            .hint("#99aab5")
            .submit(submit_hex);
        hex.item = draft.id.clone();
        wants.push(hex);
    }
    if icon {
        wants.push(
            Want::new(EMOJI, "", typed_emoji)
                .hint(tr("common.emoji"))
                .submit(submit_emoji),
        );
    }
    wants
}

fn editor_wants(
    app: &Application,
    page: &RolesPage,
    draft: &RoleDraft,
    role: &RoleDetail,
) -> Vec<Want> {
    let Some(core) = app.state.server_settings.as_ref() else {
        return Vec::new();
    };
    let rules = app.role_rules(&core.server);
    let usable = !core.saving && rules.lock(&role.id, role.position).is_none();
    match draft.tab {
        RoleTab::Display => display_wants(draft, usable, usable && page.icon_editable(&rules)),
        RoleTab::Permissions => vec![
            Want::new(
                PERMISSION_SEARCH,
                page.permission_search.clone(),
                permission_search,
            )
            .hint(tr("server_settings.editor.search_permissions"))
            .search(false),
        ],
        RoleTab::Members => vec![
            Want::new(MEMBER_SEARCH, draft.member_search.clone(), member_search)
                .hint(tr("server_settings.members.search_members"))
                .search(false),
        ],
    }
}

pub(crate) fn roles_fields(app: &Application, page: &RolesPage) -> Vec<Want> {
    let mut wants = match (&page.open, page.open_role()) {
        (Some(draft), Some(role)) => editor_wants(app, page, draft, role),
        _ => vec![
            Want::new(SEARCH, page.search.clone(), search)
                .hint(tr("server_settings.list.search_roles"))
                .search(false),
        ],
    };
    if let Some(adding) = &page.adding {
        wants.push(
            Want::new(CANDIDATES, adding.query.clone(), candidates)
                .hint(tr("server_settings.members.search_members_2"))
                .focused(),
        );
    }
    wants
}
