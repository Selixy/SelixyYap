use gpui::{AnyElement, IntoElement, ParentElement};
use selixyyap_core::{application::RoleInput, i18n::tr};

use super::{colours::role_colours, icon::role_icon};
use crate::{
    common::{Toggle, Ui, entry, page as column, required_group, rule},
    pages::server::people::roles::{Edit, NAME, send_role},
};

pub(crate) fn role_display(ui: Ui<'_>, edit: &Edit<'_>) -> AnyElement {
    let (draft, editable) = (edit.draft, edit.editable);
    let name = required_group(
        ui,
        tr("server_settings.editor.role_name"),
        None,
        entry(ui, (NAME, ""), &draft.name, editable),
    );
    let colour = required_group(
        ui,
        tr("server_settings.editor.role_color"),
        Some(tr("server_settings.editor.members_use_the_color_of_the_highest_rol").into()),
        role_colours(ui, edit),
    );
    let hoist = Toggle::new(
        tr("server_settings.editor.display_role_members_separately_from_onl"),
        draft.hoist,
    )
    .row(
        ui,
        "role-hoist",
        editable.then(|| send_role(ui, RoleInput::Hoist)),
    );
    let mentionable = Toggle::new(
        tr("server_settings.editor.allow_anyone_to_mention_this_role"),
        draft.mentionable,
    )
    .about(tr(
        "server_settings.editor.note_members_with_the_mention_everyone_h",
    ))
    .row(
        ui,
        "role-mentionable",
        editable.then(|| send_role(ui, RoleInput::Mentionable)),
    );
    column()
        .child(name)
        .child(rule())
        .child(colour)
        .child(role_icon(ui, edit))
        .child(hoist)
        .child(mentionable)
        .into_any_element()
}
