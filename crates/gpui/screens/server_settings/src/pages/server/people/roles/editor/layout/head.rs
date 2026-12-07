use gpui::{
    AnyElement, App, ClickEvent, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_core::{
    application::{RoleInput, RoleTab},
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::{Glyph, Icon, brand_text_color, metrics};

use crate::common::{Ui, line, note};
use crate::pages::server::people::roles::{Edit, role_menu, send_role};

fn tab(
    ui: Ui<'_>,
    id: &'static str,
    (words, open): (String, bool),
    press: Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
) -> AnyElement {
    let (brand, faint, rest) = (
        brand_text_color(ui.cx),
        ui.ink(|theme| theme.faint),
        ui.ink(|theme| theme.secondary),
    );
    let text = ui.ink(|theme| theme.text);
    let ink = match (&press, open) {
        (None, _) => faint,
        (Some(_), true) => brand,
        (Some(_), false) => rest,
    };
    let bar = div()
        .absolute()
        .bottom(px(-metrics::ROLE_TAB_RULE / 2.0))
        .left_0()
        .right_0()
        .h(px(metrics::ROLE_TAB_RULE))
        .bg(if open {
            brand
        } else {
            gpui::transparent_black()
        });
    let tab = div()
        .id(id)
        .relative()
        .flex_none()
        .h(px(metrics::ROLE_TAB_HEIGHT))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_TEXT_SIZE))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(ink)
        .child(words)
        .child(bar);
    match press {
        Some(press) if !open => tab
            .cursor_pointer()
            .hover(move |style| style.text_color(text))
            .on_click(press)
            .into_any_element(),
        _ => tab.into_any_element(),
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
        .items_start()
        .gap(px(metrics::ROLE_TAB_GAP))
        .border_b(px(metrics::ROLE_TAB_RULE))
        .border_color(ui.ink(|theme| theme.border_normal))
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

fn heading_words(edit: &Edit<'_>) -> String {
    if edit.everyone() {
        tr("common.default_permissions").to_owned()
    } else {
        fill(tr("server_settings.editor.edit_role"), &[&edit.role.name])
    }
}

pub(super) fn editor_head(ui: Ui<'_>, edit: &Edit<'_>) -> AnyElement {
    let editable = edit.editable && edit.role.managed.is_none() && !edit.everyone();
    let more = role_menu(ui, &edit.role.id, editable).map(|open| {
        div()
            .id("role-editor-more")
            .cursor_pointer()
            .on_click(open)
            .child(
                Glyph::new(Icon::Ellipsis)
                    .size(metrics::ICON)
                    .color(ui.ink(|theme| theme.text)),
            )
    });
    let title = line()
        .h(px(metrics::ROLE_TITLE_HEIGHT))
        .justify_between()
        .child(
            div()
                .text_size(px(metrics::TEXT_SIZE))
                .line_height(px(metrics::LINE_HEIGHT))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(ui.ink(|theme| theme.text))
                .child(heading_words(edit)),
        )
        .children(more);
    let notice = (!edit.notice.is_empty()).then(|| {
        div()
            .w_full()
            .mt(px(metrics::SPACE_MD))
            .px(px(metrics::SPACE_SM))
            .py(px(metrics::SPACE_XS))
            .rounded(px(metrics::RADIUS_XS))
            .bg(ui.ink(|theme| theme.raised))
            .child(note(ui, edit.notice))
    });
    div()
        .flex()
        .flex_col()
        .flex_none()
        .pt(px(metrics::LAYER_TOP))
        .pb(px(metrics::ROLE_HEAD_BOTTOM))
        .child(title)
        .children(notice)
        .child(div().pt(px(metrics::ROLE_TABS_TOP)).child(tabs(ui, edit)))
        .into_any_element()
}
