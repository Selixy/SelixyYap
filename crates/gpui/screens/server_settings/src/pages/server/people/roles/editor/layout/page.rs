use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{RoleRules, RoleTab, RolesPage, ServerSettings},
    chat::RoleDetail,
};
use selixyyap_gpui_kit::{Scrollbar, Scroller, metrics};

use super::{head::editor_head, side::roles_side};
use crate::common::Ui;
use crate::pages::server::people::roles::{Edit, role_display, role_members, role_permissions};

pub(crate) fn role_editor(
    ui: Ui<'_>,
    core: &ServerSettings,
    page: &RolesPage,
    shown: (&RoleDetail, &RoleRules),
) -> AnyElement {
    let Some(edit) = Edit::new(core, page, shown) else {
        return div().into_any_element();
    };
    let side = roles_side(ui, page, &edit.role.id, !core.saving);
    let head = editor_head(ui, &edit);
    let column = div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(metrics::ROLE_EDITOR_WIDTH))
        .ml(px(metrics::ROLE_EDITOR_INSET));
    let body = match edit.draft.tab {
        RoleTab::Display => div()
            .pt(px(metrics::SPACE_MD))
            .child(role_display(ui, &edit))
            .into_any_element(),
        RoleTab::Permissions => role_permissions(ui, &edit),
        RoleTab::Members => {
            let members = div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .pt(px(metrics::SPACE_XS))
                .child(role_members(ui, &edit));
            return frame(side, column.h_full().child(head).child(members));
        }
    };
    let main = Scroller::new("role-editor")
        .bar(Scrollbar::Auto)
        .flex_1()
        .h_full()
        .child(column.child(head).child(body));
    frame(side, main)
}

fn frame(side: AnyElement, main: impl IntoElement) -> AnyElement {
    div()
        .flex()
        .size_full()
        .child(side)
        .child(main)
        .into_any_element()
}
