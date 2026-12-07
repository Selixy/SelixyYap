use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{RoleInput, RoleRules, RolesPage, ServerSettings},
    i18n::tr,
    links::PERMISSIONS_HELP,
};
use selixyyap_gpui_kit::{ButtonKind, metrics};

use super::{everyone::everyone_card, table::table};
use crate::common::{
    Ui, button, intro, line, page as column, rule, section_title, stack, title, web_linked,
};
use crate::pages::server::people::roles::{SEARCH, send_role};

fn controls(ui: Ui<'_>, ready: bool) -> AnyElement {
    let search = ui.screen.fields.input(SEARCH, "");
    let create = button(
        "role-create",
        tr("server_settings.list.create_role"),
        ButtonKind::Primary,
        ready.then(|| send_role(ui, RoleInput::Create)),
    );
    line()
        .gap(px(metrics::SPACE_MD))
        .child(div().flex_1().children(search))
        .child(create)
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
    let help = tr("server_settings.list.need_help_with_permissions");
    let colours = format!(
        "{} {help}",
        tr("server_settings.list.members_use_the_color_of_the_highest_rol")
    );
    let colours = div()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .text_color(ui.ink(|theme| theme.text))
        .child(web_linked(
            ui,
            "roles-help",
            (colours.into(), &help),
            PERMISSIONS_HELP,
        ));
    let head = div()
        .flex()
        .flex_col()
        .child(title(ui, tr("common.roles_2")))
        .child(intro(ui, about).font_weight(gpui::FontWeight::NORMAL));
    column()
        .gap(px(metrics::SPACE_XL))
        .child(
            stack()
                .gap(px(metrics::SPACE_MD))
                .child(head)
                .child(everyone_card(ui, page.everyone())),
        )
        .child(
            stack()
                .child(controls(ui, !core.saving))
                .child(colours),
        )
        .child(table(ui, page, rules, !core.saving))
        .into_any_element()
}
