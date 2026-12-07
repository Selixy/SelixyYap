// The last block of the account page: disable or close the account, each opening Discord.
use gpui::{AlignSelf, AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, metrics};

use crate::common::{
    BUTTON_ROW_EXTRA_PAD, CONTROL_BUTTON_MIN_WIDTH, ROW_GAP, Ui, described, open_account,
    setting_row,
};

fn account_button(id: &'static str, words: &'static str, kind: ButtonKind) -> AnyElement {
    let button = Button::new(id, words)
        .kind(kind)
        .size(ButtonSize::Lg)
        .px(px(metrics::SPACE_MD))
        .min_w(px(CONTROL_BUTTON_MIN_WIDTH))
        .on_click(open_account);
    let mut centred = div().child(button);
    centred.style().align_self = Some(AlignSelf::Center);
    centred.into_any_element()
}

pub(in super::super) fn close_section(ui: Ui<'_>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(ROW_GAP))
        .child(div().py(px(BUTTON_ROW_EXTRA_PAD)).child(setting_row(
            ui,
            tr("settings.account.disable_your_account"),
            described(ui, tr("settings.account.temporarily_disable_your_account")),
            Some(account_button(
                "account-disable",
                tr("settings.account.disable_account"),
                ButtonKind::SecondaryDanger,
            )),
        )))
        .child(div().py(px(BUTTON_ROW_EXTRA_PAD)).child(setting_row(
            ui,
            tr("settings.account.close_your_account"),
            described(ui, tr("settings.account.permanently_close_your_account")),
            Some(account_button(
                "account-delete",
                tr("settings.account.delete_account"),
                ButtonKind::Danger,
            )),
        )))
        .into_any_element()
}
