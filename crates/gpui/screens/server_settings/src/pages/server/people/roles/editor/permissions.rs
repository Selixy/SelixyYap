use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use selixyyap_core::{
    application::{PermissionInfo, RoleInput},
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, Scroller, Tooltip, metrics};
use selixyyap_server_settings::{permission_why, permissions_clearable, shown_permissions};

use super::edit::Edit;
use crate::{
    common::{Toggle, Ui, button, heading, line, note, rule, stack},
    pages::server::people::roles::{PERMISSION_SEARCH, send_role},
};

fn clear_button(ui: Ui<'_>, edit: &Edit<'_>) -> AnyElement {
    let held = edit.draft.permissions;
    let clearable = permissions_clearable(edit.rules, &edit.role.id, held);
    let clear = button(
        "role-clear-permissions",
        tr("server_settings.editor.clear_permissions"),
        ButtonKind::Secondary,
        (edit.editable && held != 0 && clearable)
            .then(|| send_role(ui, RoleInput::ClearPermissions)),
    );
    if clearable {
        return clear.into_any_element();
    }
    div()
        .id("role-clear-tip")
        .tooltip(Tooltip::text(tr(
            "server_settings.editor.you_cannot_clear_permissions_because_it",
        )))
        .child(clear)
        .into_any_element()
}

fn permission_row(ui: Ui<'_>, edit: &Edit<'_>, info: &PermissionInfo) -> AnyElement {
    let bit = 1u64 << info.bit;
    let on = edit.draft.permissions & bit != 0;
    let lock = edit.rules.permission_lock(&edit.role.id, bit, on);
    let why = permission_why(lock);
    let shown = if edit.lock.is_some() {
        edit.notice
    } else {
        why
    };
    let press =
        (edit.editable && why.is_empty()).then(|| send_role(ui, RoleInput::Permission(bit)));
    let toggle = Toggle::new(tr(info.title), on)
        .about(tr(info.description))
        .locked(shown)
        .row(ui, ("role-permission", info.bit as usize), press);
    let warning = info.warning.map(|words| {
        note(ui, tr(words))
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(ui.ink(|theme| theme.text))
    });
    stack()
        .py(px(metrics::SPACE_XS))
        .child(toggle)
        .children(warning)
        .child(rule())
        .into_any_element()
}

pub(super) fn role_permissions(ui: Ui<'_>, edit: &Edit<'_>) -> AnyElement {
    let search = ui.screen.fields.input(PERMISSION_SEARCH, "");
    let mut rows = Vec::new();
    for (group, shown) in shown_permissions(edit.page) {
        rows.push(
            heading(ui, tr(group.heading).to_uppercase())
                .pt(px(metrics::SPACE_MD))
                .into_any_element(),
        );
        rows.extend(shown.into_iter().map(|info| permission_row(ui, edit, info)));
    }
    let list = if rows.is_empty() {
        note(ui, tr("server_settings.editor.no_permissions_found")).into_any_element()
    } else {
        Scroller::new("role-permissions")
            .flex_1()
            .min_h_0()
            .pr(px(metrics::SPACE_SM))
            .children(rows)
            .into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap(px(metrics::SPACE_MD))
        .child(
            line()
                .child(div().flex_1().children(search))
                .child(clear_button(ui, edit)),
        )
        .child(list)
        .into_any_element()
}
