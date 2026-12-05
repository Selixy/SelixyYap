// La page Invitations : titre, actions, titres de colonnes et liste virtuelle des invitations.

use std::ops::Range;

use gpui::{
    AnyElement, App, IntoElement, ParentElement, SharedString, Styled, div, px,
};
use selixyyap_core::{
    application::{Action, Application, InviteInput, InvitesPage, ServerSettings, SettingsPage},
    chat::Permission,
    clock,
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, ScrolledList, metrics};
use selixyyap_server_settings::INVITE_COLUMNS;

use super::{
    row::invite_row,
    tick::{Tick, counting},
};
use crate::{
    common::{Env, Ui, button, heading, intro, line, stack, title},
    pages::server::people::table::headings,
};

fn open(app: &Application) -> Option<(&ServerSettings, &InvitesPage)> {
    let core = app.state.server_settings.as_ref()?;
    match core.page.as_ref()? {
        SettingsPage::Invites(page) => Some((core, &**page)),
        _ => None,
    }
}

fn rows(env: &Env, range: Range<usize>, cx: &App) -> Vec<AnyElement> {
    env.with(cx, |ui| {
        let Some((core, page)) = open(ui.app) else {
            return Vec::new();
        };
        let roles = ui.app.server_roles(&core.server);
        let paused = page.paused(clock::now_ms() / 1000);
        range
            .filter_map(|index| {
                let listed = page.invites.get(index)?;
                Some(invite_row(ui, index, listed, (&roles, paused)))
            })
            .collect()
    })
    .unwrap_or_default()
}

fn actions(ui: Ui<'_>, core: &ServerSettings, page: &InvitesPage) -> AnyElement {
    let paused = page.paused(clock::now_ms() / 1000);
    let words = if page.invites.is_empty() {
        tr("server_settings.people.no_active_invite_links")
    } else {
        tr("server_settings.people.active_invite_links")
    };
    let (label, kind) = if paused {
        (
            tr("server_settings.people.enable_invites"),
            ButtonKind::Primary,
        )
    } else {
        (
            tr("server_settings.people.pause_invites"),
            ButtonKind::SecondaryDanger,
        )
    };
    let security = button(
        "invites-security",
        label,
        kind,
        Some(ui.handle.send(|| Action::Invites(InviteInput::Security))),
    );
    let create = ui.app.may(&core.server, Permission::CreateInvite).then(|| {
        button(
            "invites-create",
            tr("server_settings.people.create_invite_link"),
            ButtonKind::Primary,
            Some(ui.handle.send(|| Action::Invites(InviteInput::Create))),
        )
    });
    line()
        .child(div().flex_1().child(heading(ui, words)))
        .child(security)
        .children(create)
        .into_any_element()
}

fn list(ui: Ui<'_>, count: usize, live: bool) -> AnyElement {
    let env = Env::of(ui);
    ScrolledList::new(
        SharedString::from("invites-rows"),
        count,
        move |range, window, cx| {
            if live {
                window.use_keyed_state("invites-tick", cx, |_, cx| Tick::new(cx));
            }
            rows(&env, range, cx)
        },
    )
    .into_any_element()
}

pub(crate) fn invites_page(ui: Ui<'_>, core: &ServerSettings, page: &InvitesPage) -> AnyElement {
    let mut parts = stack()
        .flex_1()
        .min_h_0()
        .gap(px(metrics::SPACE_SM))
        .child(title(ui, tr("common.invites")))
        .child(intro(
            ui,
            tr("server_settings.people.create_an_invite_link_anyone_can_use_to"),
        ))
        .child(actions(ui, core, page));
    if !page.invites.is_empty() {
        parts = parts
            .child(headings(ui, INVITE_COLUMNS.iter().copied()))
            .child(list(ui, page.invites.len(), counting(page)));
    }
    parts.into_any_element()
}
