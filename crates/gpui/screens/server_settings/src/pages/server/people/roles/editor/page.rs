use gpui::{
    AnyElement, App, ClickEvent, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_core::{
    application::{RoleInput, RoleRules, RoleTab, RolesPage, ServerSettings},
    chat::RoleDetail,
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::{Glyph, Icon, metrics};

use super::{display::role_display, edit::Edit, permissions::role_permissions};
use crate::common::{Ui, label, line, note, rule, title};
use crate::pages::server::people::roles::{role_members, send_role};

const TAB: f32 = 36.0;
const UNDERLINE: f32 = 2.0;

fn tab(
    ui: Ui<'_>,
    id: &'static str,
    (words, open): (String, bool),
    press: Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
) -> AnyElement {
    let (text, faint, rest) = (
        ui.ink(|theme| theme.text),
        ui.ink(|theme| theme.faint),
        ui.ink(|theme| theme.secondary),
    );
    let ink = match (&press, open) {
        (None, _) => faint,
        (Some(_), true) => text,
        (Some(_), false) => rest,
    };
    let bar = div()
        .absolute()
        .bottom_0()
        .left_0()
        .right_0()
        .h(px(UNDERLINE))
        .bg(if open {
            ui.ink(|theme| theme.accent)
        } else {
            gpui::transparent_black()
        });
    let tab = div()
        .id(id)
        .relative()
        .flex_none()
        .h(px(TAB))
        .px(px(metrics::SPACE_XXS))
        .pt(px(6.0))
        .text_size(px(metrics::TEXT_SIZE))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(ink)
        .child(words)
        .child(bar);
    match press {
        Some(press) => tab
            .cursor_pointer()
            .hover(move |style| style.text_color(text))
            .on_click(press)
            .into_any_element(),
        None => tab.into_any_element(),
    }
}

fn back(ui: Ui<'_>) -> AnyElement {
    let ink = ui.ink(|theme| theme.secondary);
    let lit = ui.ink(|theme| theme.text);
    line()
        .id("roles-back")
        .w_auto()
        .gap(px(metrics::SPACE_XXS))
        .cursor_pointer()
        .text_color(ink)
        .hover(move |style| style.text_color(lit))
        .on_click(send_role(ui, RoleInput::Open(None)))
        .child(
            Glyph::new(Icon::ChevronLeft)
                .size(metrics::ICON_SMALL)
                .color(ink),
        )
        .child(label(ui, tr("common.back")).text_color(ink))
        .into_any_element()
}

fn heading_words(page: &RolesPage, role: &RoleDetail) -> String {
    if page.is_everyone(&role.id) {
        tr("common.default_permissions").to_owned()
    } else {
        fill(tr("server_settings.editor.edit_role"), &[&role.name])
    }
}

fn tabs(ui: Ui<'_>, edit: &Edit<'_>) -> AnyElement {
    let (draft, role, everyone) = (edit.draft, edit.role, edit.everyone());
    let go = |which: RoleTab, enabled: bool| enabled.then(|| send_role(ui, RoleInput::Tab(which)));
    let members = fill(
        tr("server_settings.editor.manage_members"),
        &[&role.members],
    );
    line()
        .gap(px(metrics::SPACE_LG))
        .child(tab(
            ui,
            "role-tab-display",
            (
                tr("server_settings.editor.display").into(),
                draft.tab == RoleTab::Display,
            ),
            go(RoleTab::Display, !everyone),
        ))
        .child(tab(
            ui,
            "role-tab-permissions",
            (
                tr("common.permissions").into(),
                draft.tab == RoleTab::Permissions,
            ),
            go(RoleTab::Permissions, true),
        ))
        .child(tab(
            ui,
            "role-tab-members",
            (members, draft.tab == RoleTab::Members),
            go(RoleTab::Members, !everyone),
        ))
        .into_any_element()
}

pub(crate) fn role_editor(
    ui: Ui<'_>,
    core: &ServerSettings,
    page: &RolesPage,
    shown: (&RoleDetail, &RoleRules),
) -> AnyElement {
    let Some(edit) = Edit::new(core, page, shown) else {
        return div().into_any_element();
    };
    let notice = (!edit.notice.is_empty()).then(|| {
        div()
            .w_full()
            .px(px(metrics::SPACE_SM))
            .py(px(metrics::SPACE_XS))
            .rounded(px(metrics::RADIUS_XS))
            .bg(ui.ink(|theme| theme.raised))
            .child(note(ui, edit.notice))
    });
    let body = match edit.draft.tab {
        RoleTab::Display => role_display(ui, &edit),
        RoleTab::Permissions => role_permissions(ui, &edit),
        RoleTab::Members => role_members(ui, &edit),
    };
    let column = div().flex().flex_col().w_full().gap(px(metrics::SPACE_MD));
    let column = if edit.draft.tab == RoleTab::Display {
        column
    } else {
        column.flex_1().min_h_0()
    };
    column
        .child(back(ui))
        .child(title(ui, heading_words(page, shown.0)))
        .children(notice)
        .child(tabs(ui, &edit))
        .child(rule())
        .child(body)
        .into_any_element()
}
