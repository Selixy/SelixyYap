use gpui::{
    AnyElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, div,
    px,
};
use selixyyap_core::i18n::{tr, trn};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Glyph, Icon, metrics};

use super::{
    contact::{button_row, contacts},
    standing::standing_section,
    tail::{close_section, family_section},
};
use crate::common::{
    CONTROL_BUTTON_MIN_WIDTH, Ui, control_item, open_account, page_section, setting_label,
};

pub(super) fn edit(id: &'static str) -> Button {
    Button::new(SharedString::from(format!("edit-{id}")), tr("common.edit"))
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Lg)
        .px(px(metrics::SPACE_MD))
        .min_w(px(CONTROL_BUTTON_MIN_WIDTH))
        .on_click(open_account)
}

fn username(ui: Ui<'_>, words: String) -> AnyElement {
    let trailing = div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_MD))
        .child(setting_label(ui, words))
        .child(edit("username"));
    button_row(
        ui,
        tr("settings.account.username"),
        trailing.into_any_element(),
    )
}

fn linked_row(ui: Ui<'_>, id: &'static str, label: &'static str, words: String) -> AnyElement {
    let trailing = div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_SM))
        .child(setting_label(ui, words))
        .child(
            Glyph::new(Icon::ChevronLargeRight)
                .size(metrics::ICON)
                .color(ui.ink(|theme| theme.secondary)),
        );
    let trailing = trailing.into_any_element();
    control_item(ui, (id, true), None, label, Vec::new(), trailing)
        .on_click(open_account)
        .into_any_element()
}

pub(crate) fn account_sections(ui: Ui<'_>) -> Vec<AnyElement> {
    let state = ui.handle.session().read(ui.cx).state();
    let name = state.account_username.clone().unwrap_or_default();
    let mfa = if state.account_mfa {
        tr("settings.account.enabled")
    } else {
        tr("settings.account.disabled")
    };
    let devices = state
        .account_devices
        .map(|count| trn("{n} device", "{n} devices", count));
    let mut info = vec![username(ui, name)];
    info.extend(contacts(ui));
    vec![
        page_section(ui, tr("settings.account.account_info"), info),
        page_section(
            ui,
            tr("settings.account.password_and_security"),
            vec![
                button_row(
                    ui,
                    tr("common.password"),
                    edit("password").into_any_element(),
                ),
                linked_row(
                    ui,
                    "two-factor",
                    tr("settings.account.multi_factor_authentication"),
                    mfa.to_owned(),
                ),
                linked_row(
                    ui,
                    "devices",
                    tr("settings.account.logged_in_devices"),
                    devices.unwrap_or_default(),
                ),
            ],
        ),
        standing_section(ui),
        family_section(ui),
        close_section(ui),
    ]
}
