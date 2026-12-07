use gpui::AnyElement;
use selixyyap_core::{
    application::Action,
    i18n::tr,
    selixyyap_discord::{age_gate::AgeGate, privacy::Change},
};

use crate::common::{Toggle, Ui};

fn gate(
    ui: Ui<'_>,
    gate: AgeGate,
    (id, title, about): (&'static str, &'static str, &'static str),
) -> AnyElement {
    let state = ui.handle.session().read(ui.cx).state();
    let open = state.discord_privacy.age_gate_open(gate);
    let press = ui
        .handle
        .send(move || Action::ChangePrivacy(Change::AgeGate(gate, !open)));
    Toggle::new(tr(title), open)
        .about(tr(about))
        .row(ui, id, Some(press))
}

pub(super) fn gates(ui: Ui<'_>) -> [AnyElement; 2] {
    [
        gate(
            ui,
            AgeGate::Commands,
            (
                "age-commands",
                "settings.messaging.age_restricted_commands",
                "settings.messaging.age_restricted_commands_about",
            ),
        ),
        gate(
            ui,
            AgeGate::Guilds,
            (
                "age-guilds",
                "settings.messaging.age_restricted_servers",
                "settings.messaging.age_restricted_servers_about",
            ),
        ),
    ]
}
