use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Glyph, Icon, metrics};

use super::contact::contacts;
use crate::common::{Ui, open_account, page_section, setting_label, setting_row};

pub(super) fn edit(id: &'static str) -> Button {
    Button::new(SharedString::from(format!("edit-{id}")), tr("common.edit"))
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Lg)
        .on_click(open_account)
}

fn username(ui: Ui<'_>, words: String) -> AnyElement {
    let trailing = div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_MD))
        .child(setting_label(ui, words))
        .child(edit("username"));
    setting_row(
        ui,
        tr("settings.account.username"),
        Vec::new(),
        Some(trailing.into_any_element()),
    )
}

fn two_factor(ui: Ui<'_>, on: bool) -> AnyElement {
    let words = if on {
        tr("settings.account.enabled")
    } else {
        tr("settings.account.disabled")
    };
    let trailing = div()
        .id("two-factor")
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_SM))
        .cursor_pointer()
        .on_click(open_account)
        .child(setting_label(ui, words))
        .child(
            Glyph::new(Icon::ChevronRight)
                .size(metrics::ICON)
                .color(ui.ink(|theme| theme.text)),
        );
    setting_row(
        ui,
        tr("settings.account.multi_factor_authentication"),
        Vec::new(),
        Some(trailing.into_any_element()),
    )
}

pub(crate) fn account_sections(ui: Ui<'_>) -> Vec<AnyElement> {
    let state = ui.handle.session().read(ui.cx).state();
    let name = state.account_username.clone().unwrap_or_default();
    let mfa = state.account_mfa;
    let mut info = vec![username(ui, name)];
    info.extend(contacts(ui));
    vec![
        page_section(ui, tr("settings.account.account_info"), info),
        page_section(
            ui,
            tr("settings.account.password_and_security"),
            vec![
                setting_row(
                    ui,
                    tr("common.password"),
                    Vec::new(),
                    Some(edit("password").into_any_element()),
                ),
                two_factor(ui, mfa),
            ],
        ),
    ]
}
