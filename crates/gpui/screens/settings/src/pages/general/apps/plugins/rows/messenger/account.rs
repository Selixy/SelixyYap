use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, SharedString, Styled, div, px,
};
use selixyyap_core::{application::Action, bridges::BridgeStatus, i18n::tr, network::Network};
use selixyyap_gpui_kit::{Button, ButtonKind, metrics};

use super::ask;
use crate::common::{Ui, button, note, problem};

fn words(status: Option<&BridgeStatus>) -> SharedString {
    match status {
        None | Some(BridgeStatus::Failed(_) | BridgeStatus::Unlinked) => {
            tr("settings.messengers.not_linked").into()
        }
        Some(status) if status.linking() => tr("settings.messengers.linking").into(),
        Some(BridgeStatus::Connected) => tr("settings.messengers.connected").into(),
        Some(BridgeStatus::Connecting) => tr("common.connecting").into(),
        Some(BridgeStatus::Disconnected(reason)) if !reason.is_empty() => reason.clone().into(),
        Some(_) => tr("settings.messengers.disconnected").into(),
    }
}

pub(super) fn press(
    ui: Ui<'_>,
    id: &'static str,
    label: &'static str,
    kind: ButtonKind,
    action: Option<impl Fn() -> Action + 'static>,
) -> Button {
    let send = action.map(|action| {
        ui.handle
            .act(move |screen, _, cx| screen.send_link(action(), cx))
    });
    button(id, label, kind, send)
}

fn buttons(ui: Ui<'_>, network: Network, status: Option<&BridgeStatus>) -> Vec<Button> {
    let secondary = ButtonKind::Secondary;
    match status {
        None | Some(BridgeStatus::Failed(_) | BridgeStatus::Unlinked) => vec![press(
            ui,
            "messenger-link",
            tr("common.link"),
            ButtonKind::Primary,
            Some(move || Action::BridgeWarn(network)),
        )],
        Some(status) if status.linking() => vec![press(
            ui,
            "messenger-cancel",
            tr("common.cancel"),
            secondary,
            Some(move || Action::BridgeCancel(network)),
        )],
        Some(status) => {
            let busy = ui.app.state.bridge_resync.contains(&network);
            let label = if busy {
                tr("settings.messengers.reloading")
            } else {
                tr("settings.messengers.reload_conversations")
            };
            let ready = *status == BridgeStatus::Connected && !busy;
            vec![
                press(
                    ui,
                    "messenger-reload",
                    label,
                    secondary,
                    ready.then_some(move || Action::BridgeResync(network)),
                ),
                press(
                    ui,
                    "messenger-unlink",
                    tr("common.unlink"),
                    ButtonKind::Danger,
                    Some(move || Action::BridgeUnlink(network)),
                ),
            ]
        }
    }
}

pub(in super::super) fn account(ui: Ui<'_>, network: Network) -> AnyElement {
    let state = &ui.app.state;
    let status = state.bridges.get(&network);
    let head = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(metrics::SPACE_SM))
        .child(note(ui, words(status)))
        .child(
            div()
                .flex()
                .flex_none()
                .gap(px(metrics::SPACE_XS))
                .children(buttons(ui, network, status)),
        );
    let warned = state.bridge_warning == Some(network);
    let below = match status {
        Some(BridgeStatus::Failed(reason)) => Some(problem(ui, reason.clone()).into_any_element()),
        Some(BridgeStatus::Qr(_)) => Some(ask::code(ui)),
        Some(BridgeStatus::Ask { kind, prompt, url }) => {
            Some(ask::question(ui, network, kind, [prompt, url]))
        }
        _ => None,
    };
    div()
        .id(SharedString::from(format!("messenger-{}", network.label())))
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_SM))
        .pb(px(metrics::SPACE_MD))
        .child(head)
        .children(warned.then(|| ask::risk(ui, network)))
        .children(below)
        .into_any_element()
}
