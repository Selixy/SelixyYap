use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use selixyyap_core::{
    application::{Action, OwnershipInput, TransferAsk},
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, Glyph, Icon, Modal, metrics};

use super::{dialog::sentence, fields::CODE};
use crate::common::{Ui, answers, avatar, checkbox, heading, line, note, problem, stack};

const FACE: f32 = 80.0;
const ARROW: f32 = 24.0;

fn code_part(ui: Ui<'_>, ask: &TransferAsk) -> Vec<AnyElement> {
    let input = ui.screen.fields.input(CODE, "");
    let resend = if ask.resent {
        div()
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .text_color(ui.ink(|theme| theme.live))
            .child(tr("server_settings.ownership.verification_code_sent"))
            .into_any_element()
    } else {
        let free = !ask.sending && !ask.resending;
        let words = div()
            .id("transfer-resend")
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .text_color(ui.ink(|theme| theme.link))
            .child(tr(
                "server_settings.ownership.didn_t_receive_a_code_or_it_expired_rese",
            ));
        match free {
            true => words
                .cursor_pointer()
                .on_click(ui.handle.send(|| Action::Ownership(OwnershipInput::Resend)))
                .into_any_element(),
            false => words.into_any_element(),
        }
    };
    vec![
        note(
            ui,
            tr("server_settings.ownership.check_your_email_we_sent_you_a_verificat"),
        )
        .into_any_element(),
        stack()
            .child(heading(
                ui,
                tr("server_settings.ownership.verification_code"),
            ))
            .children(input.map(|input| div().w_full().child(input)))
            .children(ask.error.clone().map(|error| problem(ui, error)))
            .child(resend)
            .into_any_element(),
    ]
}

fn faces(ui: Ui<'_>, ask: &TransferAsk) -> AnyElement {
    let me = ui.app.state.account_name.as_deref().unwrap_or_default();
    let mine = ui.app.state.account_avatar.as_deref().unwrap_or_default();
    line()
        .justify_center()
        .gap(px(metrics::SPACE_LG))
        .child(avatar(ui, "transfer-me", (mine, me), FACE))
        .child(
            Glyph::new(Icon::ChevronRight)
                .size(ARROW)
                .color(ui.ink(|theme| theme.muted)),
        )
        .child(avatar(
            ui,
            "transfer-to",
            (&ask.to.avatar, &ask.to.name),
            FACE,
        ))
        .into_any_element()
}

fn agree(ui: Ui<'_>, ask: &TransferAsk, tag: &str) -> AnyElement {
    let ink = ui.ink(|theme| theme.secondary);
    let ink = if ask.verified { ink.opacity(0.5) } else { ink };
    let words = sentence(
        tr("server_settings.ownership.i_acknowledge_that_by_transferring_owner"),
        &[tag],
        ink,
    );
    let row = line()
        .id("transfer-agree")
        .items_start()
        .child(checkbox(ui, ask.agreed, false))
        .child(div().flex_1().child(words));
    match !ask.verified && !ask.sending {
        true => row
            .cursor_pointer()
            .on_click(ui.handle.send(|| Action::Ownership(OwnershipInput::Agree)))
            .into_any_element(),
        false => row.into_any_element(),
    }
}

fn confirmation(ui: Ui<'_>, server: &str, ask: &TransferAsk) -> Vec<AnyElement> {
    let name = ui
        .app
        .state
        .servers
        .iter()
        .find(|known| known.id == server)
        .map(|known| known.name.as_str())
        .unwrap_or_default();
    let tag = ask.to.username.as_deref().unwrap_or(&ask.to.name);
    let secondary = ui.ink(|theme| theme.secondary);
    let verified = ask.verified.then(|| {
        div()
            .w_full()
            .p(px(metrics::SPACE_XS))
            .rounded(px(metrics::RADIUS_XS))
            .bg(ui.ink(|theme| theme.danger).opacity(0.12))
            .child(note(
                ui,
                tr("server_settings.ownership.partnered_or_verified_servers_must_reach"),
            ))
            .into_any_element()
    });
    vec![
        sentence(
            tr("server_settings.ownership.this_will_transfer_ownership_of_0_to_1_t"),
            &[name, tag],
            secondary,
        ),
        faces(ui, ask),
    ]
    .into_iter()
    .chain(verified)
    .chain([agree(ui, ask, tag)])
    .chain(
        ask.error
            .clone()
            .map(|error| problem(ui, error).into_any_element()),
    )
    .collect()
}

pub(super) fn transfer_body(ui: Ui<'_>, server: &str, modal: Modal, ask: &TransferAsk) -> Modal {
    let cancel = || Action::Ownership(OwnershipInput::Cancel);
    let confirm = || Action::Ownership(OwnershipInput::Confirm);
    let parts = match ask.code {
        Some(_) => code_part(ui, ask),
        None => confirmation(ui, server, ask),
    };
    let label = if ask.sending {
        tr("server_settings.ownership.transferring")
    } else {
        tr("common.transfer_ownership")
    };
    let done = (
        label.into(),
        ButtonKind::Danger,
        ask.ready().then(|| ui.handle.send(confirm)),
    );
    let back = (!ask.sending).then(|| ui.handle.send(cancel));
    answers(modal.children(parts), back, done)
}
