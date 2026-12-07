use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use selixyyap_core::{
    application::{PermissionInfo, RoleInput},
    i18n::tr,
};
use selixyyap_gpui_kit::{Tooltip, brand_text_color, metrics};
use selixyyap_server_settings::{permission_why, permissions_clearable, shown_permissions};

use super::edit::Edit;
use crate::{
    common::{Toggle, Ui, line, note, rule, section_title, stack},
    pages::server::people::roles::{PERMISSION_SEARCH, send_role},
};

fn clear_button(ui: Ui<'_>, edit: &Edit<'_>) -> AnyElement {
    let held = edit.draft.permissions;
    let clearable = permissions_clearable(edit.rules, &edit.role.id, held);
    let ready = edit.editable && held != 0 && clearable;
    let clear = div()
        .id("role-clear-permissions")
        .flex_none()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(brand_text_color(ui.cx))
        .child(tr("server_settings.editor.clear_permissions"));
    let clear = if ready {
        clear
            .cursor_pointer()
            .hover(|style| style.underline())
            .on_click(send_role(ui, RoleInput::ClearPermissions))
    } else {
        clear.opacity(metrics::DISABLED_OPACITY)
    };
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
        .gap(px(metrics::SPACE_MD))
        .pb(px(metrics::SPACE_MD))
        .child(toggle)
        .children(warning)
        .child(rule())
        .into_any_element()
}

pub(crate) fn role_permissions(ui: Ui<'_>, edit: &Edit<'_>) -> AnyElement {
    let search = ui.screen.fields.input(PERMISSION_SEARCH, "");
    let mut rows = Vec::new();
    let mut clear = Some(clear_button(ui, edit));
    for (group, shown) in shown_permissions(edit.page) {
        rows.push(
            line()
                .items_start()
                .pt(px(metrics::SPACE_MD))
                .child(section_title(ui, tr(group.heading)).flex_1())
                .children(clear.take())
                .into_any_element(),
        );
        rows.extend(shown.into_iter().map(|info| permission_row(ui, edit, info)));
    }
    let list = if rows.is_empty() {
        note(ui, tr("server_settings.editor.no_permissions_found")).into_any_element()
    } else {
        div().children(rows).into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_MD))
        .child(div().children(search))
        .child(list)
        .into_any_element()
}
