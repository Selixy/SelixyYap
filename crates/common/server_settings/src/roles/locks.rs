use selixyyap_core::{
    application::{
        PermissionGroup, PermissionInfo, PermissionLock, ROLE_PERMISSIONS, RoleLock, RoleRules,
        RolesPage,
    },
    chat::RoleManager,
    i18n::tr,
};

pub fn lock_text(lock: Option<RoleLock>) -> &'static str {
    match lock {
        Some(RoleLock::Highest) => tr("server_settings.role_is_locked_because_it_is_your_highes"),
        Some(RoleLock::Higher) => tr("server_settings.role_is_locked_because_it_is_a_higher_ra"),
        None => "",
    }
}

pub fn role_notice(lock: Option<RoleLock>, managed: Option<&RoleManager>) -> &'static str {
    match (lock, managed) {
        (Some(_), _) => lock_text(lock),
        (None, Some(RoleManager::Booster)) => {
            tr("server_settings.editor.this_role_is_automatically_managed_by_di")
        }
        (None, Some(_)) => tr("server_settings.editor.this_role_is_automatically_managed_by_an"),
        (None, None) => "",
    }
}

pub fn permission_why(lock: Option<PermissionLock>) -> &'static str {
    match lock {
        Some(PermissionLock::NotHeld) => tr("common.you_cannot_modify_this_permission_becaus"),
        Some(PermissionLock::WouldLose) => {
            tr("server_settings.editor.you_cannot_modify_this_permission_becaus")
        }
        None => "",
    }
}

pub fn permissions_clearable(rules: &RoleRules, role: &str, held: u64) -> bool {
    (0..64)
        .map(|bit| 1u64 << bit)
        .filter(|bit| held & bit != 0)
        .all(|bit| rules.permission_lock(role, bit, true).is_none())
}

pub fn shown_permissions(
    page: &RolesPage,
) -> impl Iterator<Item = (&'static PermissionGroup, Vec<&'static PermissionInfo>)> {
    let query = page.permission_search.to_lowercase();
    let community = page.original.community;
    ROLE_PERMISSIONS.iter().filter_map(move |group| {
        let shown: Vec<_> = group
            .permissions
            .iter()
            .filter(|info| community || !info.community)
            .filter(|info| {
                query.is_empty()
                    || info.title.to_lowercase().contains(&query)
                    || info.description.to_lowercase().contains(&query)
            })
            .collect();
        (!shown.is_empty()).then_some((group, shown))
    })
}
