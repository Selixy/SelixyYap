use selixyyap_core::{
    application::{RoleDraft, RoleLock, RoleRules, RolesPage, ServerSettings},
    chat::RoleDetail,
};
use selixyyap_server_settings::role_notice;

pub(crate) struct Edit<'a> {
    pub core: &'a ServerSettings,
    pub page: &'a RolesPage,
    pub draft: &'a RoleDraft,
    pub role: &'a RoleDetail,
    pub rules: &'a RoleRules,
    pub lock: Option<RoleLock>,
    pub editable: bool,
    pub notice: &'static str,
}

impl<'a> Edit<'a> {
    pub fn new(
        core: &'a ServerSettings,
        page: &'a RolesPage,
        (role, rules): (&'a RoleDetail, &'a RoleRules),
    ) -> Option<Self> {
        let lock = rules.lock(&role.id, role.position);
        Some(Self {
            core,
            page,
            draft: page.open.as_ref()?,
            role,
            rules,
            lock,
            editable: !core.saving && lock.is_none(),
            notice: role_notice(lock, role.managed.as_ref()),
        })
    }

    pub fn everyone(&self) -> bool {
        self.page.is_everyone(&self.role.id)
    }
}
