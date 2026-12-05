use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use selixyyap_core::{
    application::{RoleInput, RoleRules, RolesPage, ServerSettings},
    chat::RoleDetail,
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::{ButtonKind, Glyph, Icon, metrics};

use super::{
    drag::HANDLE,
    row::{Place, role_row},
};
use crate::common::{
    CARD_ICON, Ui, button, heading, intro, line, note, page as column, rule, section_title,
    stack, title,
};
use crate::pages::server::people::roles::{SEARCH, send_role};

const MEMBERS: f32 = 80.0;
const BUTTON: f32 = 32.0;

fn everyone_card(ui: Ui<'_>, everyone: Option<&RoleDetail>) -> AnyElement {
    let name = everyone.map_or("@everyone", |role| role.name.as_str());
    let hover = ui.ink(|theme| theme.row_hover);
    let icon = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(CARD_ICON))
        .rounded(px(CARD_ICON))
        .bg(ui.ink(|theme| theme.field))
        .child(
            Glyph::new(Icon::Users)
                .size(metrics::ICON_MEDIUM)
                .color(ui.ink(|theme| theme.secondary)),
        );
    let words = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(2.0))
        .child(heading(ui, tr("common.default_permissions")))
        .child(note(
            ui,
            fill(
                tr("server_settings.list.applies_to_all_server_members"),
                &[&name],
            ),
        ));
    let card = line()
        .id("roles-everyone")
        .p(px(metrics::SPACE_SM))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ui.ink(|theme| theme.raised))
        .child(icon)
        .child(words)
        .child(
            Glyph::new(Icon::ChevronRight)
                .size(metrics::ICON_MEDIUM)
                .color(ui.ink(|theme| theme.secondary)),
        );
    match everyone {
        Some(role) => card
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .on_click(send_role(ui, RoleInput::Open(Some(role.id.clone()))))
            .into_any_element(),
        None => card.into_any_element(),
    }
}

fn controls(ui: Ui<'_>, ready: bool) -> AnyElement {
    let search = ui.screen.fields.input(SEARCH, "");
    let create = button(
        "role-create",
        tr("server_settings.list.create_role"),
        ButtonKind::Primary,
        ready.then(|| send_role(ui, RoleInput::Create)),
    );
    line()
        .child(div().flex_1().children(search))
        .child(create)
        .into_any_element()
}

fn table(ui: Ui<'_>, page: &RolesPage, rules: &RoleRules, ready: bool) -> AnyElement {
    let listed = page.listed();
    let count = listed.len();
    let may_drag = page.search.is_empty() && ready;
    let first_movable = listed
        .iter()
        .take_while(|role| rules.lock(&role.id, role.position).is_some())
        .count();
    let header = line()
        .child(div().w(px(HANDLE)))
        .child(heading(ui, fill(tr("server_settings.list.roles"), &[&count])).flex_1())
        .child(heading(ui, tr("common.members")).w(px(MEMBERS + 2.0 * BUTTON)));
    let rows = listed.into_iter().enumerate().map(|(index, role)| {
        let lock = rules.lock(&role.id, role.position);
        let place = Place {
            index,
            count,
            first_movable,
        };
        role_row(ui, role, lock, (place, may_drag && lock.is_none()))
    });
    let empty = (count == 0).then(|| note(ui, tr("server_settings.list.no_roles")));
    stack()
        .child(header)
        .child(rule())
        .children(empty)
        .children(rows)
        .into_any_element()
}

fn blank(ui: Ui<'_>, core: &ServerSettings, page: &RolesPage) -> AnyElement {
    let create = button(
        "role-create",
        tr("server_settings.list.create_first_role"),
        ButtonKind::Primary,
        (!core.saving).then(|| send_role(ui, RoleInput::Create)),
    );
    let invite = div()
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .gap(px(metrics::SPACE_XS))
        .child(section_title(
            ui,
            tr("server_settings.list.organize_your_members"),
        ))
        .child(intro(
            ui,
            tr("server_settings.list.use_roles_to_group_your_server_members_a"),
        ))
        .child(div().pt(px(metrics::SPACE_XS)).child(create));
    column()
        .child(title(ui, tr("common.roles_2")))
        .child(invite)
        .child(rule())
        .child(everyone_card(ui, page.everyone()))
        .into_any_element()
}

pub(crate) fn roles_list(
    ui: Ui<'_>,
    core: &ServerSettings,
    page: &RolesPage,
    rules: &RoleRules,
) -> AnyElement {
    if page.listed().is_empty() && page.search.is_empty() {
        return blank(ui, core, page);
    }
    let about = tr("server_settings.list.use_roles_to_group_your_server_members_a");
    let colours = tr("server_settings.list.members_use_the_color_of_the_highest_rol");
    column()
        .child(title(ui, tr("common.roles_2")))
        .child(intro(ui, about))
        .child(everyone_card(ui, page.everyone()))
        .child(controls(ui, !core.saving))
        .child(note(ui, colours))
        .child(table(ui, page, rules, !core.saving))
        .into_any_element()
}
