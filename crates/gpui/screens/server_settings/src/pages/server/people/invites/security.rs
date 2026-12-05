// Le dialogue des actions de sécurité : pause des invitations et des messages privés.

use gpui::{AnyElement, ClickEvent, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Action, InviteInput, InvitesPage, PAUSE_HOURS},
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, Modal, metrics};
use selixyyap_server_settings::PAUSES;

use crate::common::{Pick, Toggle, Ui, answers, problem, select, stack};

fn hours(ui: Ui<'_>, chosen: u8, ready: bool) -> AnyElement {
    let picks = if ready {
        PAUSE_HOURS
            .iter()
            .zip(PAUSES)
            .map(|(hours, name)| {
                let hours = *hours;
                let press = ui
                    .handle
                    .send(move || Action::Invites(InviteInput::Hours(hours)));
                Pick::new(tr(name), press).chosen(hours == chosen)
            })
            .collect()
    } else {
        Vec::new()
    };
    let index = PAUSE_HOURS
        .iter()
        .position(|hours| *hours == chosen)
        .unwrap_or(1);
    div()
        .w_full()
        .child(select(ui, "invites-hours", tr(PAUSES[index]), picks))
        .into_any_element()
}

pub(crate) fn security_dialog(ui: Ui<'_>, page: &InvitesPage) -> Option<AnyElement> {
    let draft = page.security.as_ref()?;
    let ready = !draft.saving;
    let toggle = |label, about, on, id, input: fn() -> InviteInput| {
        let press = ready.then(|| ui.handle.send(move || Action::Invites(input())));
        Toggle::new(tr(label), on)
            .about(tr(about))
            .row(ui, id, press)
    };
    let body = stack()
        .gap(px(metrics::SPACE_MD))
        .child(hours(ui, draft.hours, ready))
        .child(toggle(
            "server_settings.people.pause_invites",
            "server_settings.people.temporarily_stop_new_members_from_joinin",
            draft.invites,
            "invites-pause-invites",
            || InviteInput::PauseInvites,
        ))
        .child(toggle(
            "server_settings.people.pause_dms",
            "server_settings.people.temporarily_stop_new_direct_messages_fro",
            draft.dms,
            "invites-pause-dms",
            || InviteInput::PauseDms,
        ))
        .children(draft.error.as_ref().map(|error| problem(ui, error.clone())));
    let close = || Action::Invites(InviteInput::CloseSecurity);
    let dismiss = ui.handle.send(close);
    let save = (
        if draft.saving {
            tr("common.saving")
        } else {
            tr("common.save")
        }
        .into(),
        ButtonKind::Primary,
        (ready && draft.changed()).then(|| {
            ui.handle
                .send(|| Action::Invites(InviteInput::SaveSecurity))
        }),
    );
    let cancel = ready.then(|| ui.handle.send(close));
    Some(
        answers(
            Modal::new("invites-security")
                .title(tr("server_settings.people.security_actions"))
                .on_dismiss(move |window, cx| dismiss(&ClickEvent::default(), window, cx))
                .child(body),
            cancel,
            save,
        )
        .into_any_element(),
    )
}
