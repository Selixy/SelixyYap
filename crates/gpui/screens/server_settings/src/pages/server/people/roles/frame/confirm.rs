use gpui::AnyElement;
use selixyyap_core::{
    application::{Action, RoleConfirm, RoleInput, RolesPage},
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::ButtonKind;

use crate::common::{Cancel, Confirm, Ui};

fn confirm(page: &RolesPage, shown: &RoleConfirm) -> Confirm {
    let (title, question, answer) = match shown {
        RoleConfirm::Delete(id) => {
            let name = page.role(id).map_or("", |role| role.name.as_str());
            (
                tr("server_settings.delete_role"),
                fill(
                    tr("server_settings.are_you_sure_you_want_to_delete_the_role"),
                    &[&name],
                ),
                tr("common.delete"),
            )
        }
        RoleConfirm::RemoveMember(member) => {
            let role = page.open_role().map_or("", |role| role.name.as_str());
            (
                tr("common.remove_member"),
                fill(
                    tr("server_settings.remove_0_from_role_1"),
                    &[&member.name, &role],
                ),
                tr("common.remove"),
            )
        }
    };
    Confirm {
        title: title.into(),
        question: question.into(),
        answer: answer.into(),
        cancel: Cancel::Common,
        kind: ButtonKind::Danger,
    }
}

pub(super) fn confirm_dialog(ui: Ui<'_>, page: &RolesPage) -> Option<AnyElement> {
    let shown = page.confirm.as_ref()?;
    Some(confirm(page, shown).view(
        ui,
        || Action::Roles(RoleInput::Confirm),
        || Action::Roles(RoleInput::Cancel),
    ))
}
