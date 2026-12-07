use std::rc::Rc;

use gpui::{AnyElement, Context};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{ButtonKind, Icon};

use crate::{
    common::{Cancel, Confirm, NavSection, Press, Ui},
    root::Settings,
};

pub(crate) fn logout_entry(query: &str, cx: &mut Context<'_, Settings>) -> Option<NavSection> {
    let label = tr("common.log_out");
    let shown = label
        .to_lowercase()
        .contains(query.trim().to_lowercase().as_str());
    shown.then(|| NavSection {
        id: "log-out",
        label: label.into(),
        icon: Icon::SettingsLogout,
        selected: false,
        danger: true,
        press: Rc::new(cx.listener(|screen, _, _, cx| {
            screen.logging_out = true;
            cx.notify();
        })),
        anchor: None,
        subs: Vec::new(),
    })
}

pub(crate) fn logout_dialog(ui: Ui<'_>) -> AnyElement {
    let yes: Press = Rc::new(ui.handle.send(|| Action::Logout));
    let no: Press = Rc::new(ui.handle.act(|screen, _, _| screen.logging_out = false));
    Confirm {
        title: tr("common.log_out").into(),
        question: tr("settings.log_out_question").into(),
        answer: tr("common.log_out").into(),
        cancel: Cancel::Common,
        kind: ButtonKind::Danger,
    }
    .answered((yes, no))
}
