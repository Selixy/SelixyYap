use gpui::{AnyElement, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_core::{
    application::{RoleRules, RolesPage},
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::metrics;

use super::row::{MEMBERS, NAME, role_row};
use crate::common::{Ui, intro, note, rule, stack};

pub(crate) fn table(ui: Ui<'_>, page: &RolesPage, rules: &RoleRules, ready: bool) -> AnyElement {
    let listed = page.listed();
    let count = listed.len();
    let may_drag = page.search.is_empty() && ready;
    let column_title = |words: SharedString| {
        intro(ui, words)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .flex_none()
    };
    let header = div()
        .flex()
        .pb(px(metrics::SPACE_XS))
        .child(column_title(fill(tr("server_settings.list.roles"), &[&count]).into()).w(px(NAME)))
        .child(
            column_title(tr("common.members").into())
                .w(px(MEMBERS))
                .ml(px(metrics::SPACE_MD))
                .text_right(),
        );
    let rows = listed.into_iter().enumerate().map(|(index, role)| {
        let lock = rules.lock(&role.id, role.position);
        let row = role_row(ui, role, lock, (index, may_drag && lock.is_none()));
        stack().gap_0().child(rule()).child(row)
    });
    let empty = (count == 0).then(|| note(ui, tr("server_settings.list.no_roles")));
    let last = (count > 0).then(rule);
    stack()
        .gap_0()
        .child(header)
        .children(empty)
        .children(rows)
        .children(last)
        .into_any_element()
}
