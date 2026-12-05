use gpui::{ParentElement, Styled, div};
use selixyyap_core::{
    application::{Action, DeleteAsk, OwnershipInput},
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, Modal};

use super::{dialog::sentence, fields::SERVER_NAME};
use crate::common::{Ui, answers, heading, problem, stack};

pub(super) fn delete_body(ui: Ui<'_>, modal: Modal, ask: &DeleteAsk) -> Modal {
    let cancel = || Action::Ownership(OwnershipInput::Cancel);
    let confirm = || Action::Ownership(OwnershipInput::Confirm);
    let secondary = ui.ink(|theme| theme.secondary);
    let mut modal = modal.child(sentence(
        tr("server_settings.ownership.are_you_sure_you_want_to_delete_this_act"),
        &[&ask.name],
        secondary,
    ));
    if ask.by_name {
        let input = ui.screen.fields.input(SERVER_NAME, "");
        let wrong = ask.wrong.then(|| {
            problem(
                ui,
                tr("server_settings.ownership.you_didn_t_enter_the_server_name_correct"),
            )
        });
        modal = modal.child(
            stack()
                .child(heading(
                    ui,
                    tr("server_settings.ownership.enter_server_name"),
                ))
                .children(input.map(|input| div().w_full().child(input)))
                .children(wrong),
        );
    }
    let label = if ask.sending {
        tr("server_settings.ownership.deleting")
    } else {
        tr("common.delete_server")
    };
    let free = !ask.sending;
    let done = (
        label.into(),
        ButtonKind::Danger,
        free.then(|| ui.handle.send(confirm)),
    );
    answers(
        modal.children(ask.error.clone().map(|error| problem(ui, error))),
        free.then(|| ui.handle.send(cancel)),
        done,
    )
}
