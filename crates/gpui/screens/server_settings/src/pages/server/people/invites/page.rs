// La page Invitations : titre, actions, titres de colonnes et liste virtuelle des invitations.

use std::ops::Range;

use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, SharedString, Styled, Window, div,
    px,
};
use selixyyap_core::{
    application::{Action, InviteInput, InvitesPage, ServerSettings, SettingsPage},
    chat::Permission,
    clock,
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, ButtonSize, ScrolledList, code_family, metrics};
use selixyyap_server_settings::INVITE_COLUMNS;

use super::{
    row::{INVITE_GAP, REVOKE_SLOT, invite_row},
    tick::{Tick, counting},
};
use crate::common::{Env, Ui, button, heading, line, note, stack, title};

fn rows(env: &Env, range: Range<usize>, window: &Window, cx: &App) -> Vec<AnyElement> {
    let mono = code_family(window);
    env.with(cx, |ui| {
        let core = ui.app.state.server_settings.as_ref()?;
        let page = match core.page.as_ref()? {
            SettingsPage::Invites(page) => &**page,
            _ => return None,
        };
        let roles = ui.app.server_roles(&core.server);
        let paused = page.paused(clock::now_ms() / 1000);
        Some(
            range
                .filter_map(|index| {
                    let listed = page.invites.get(index)?;
                    Some(invite_row(
                        ui,
                        index,
                        listed,
                        (&roles, paused, mono.as_ref()),
                    ))
                })
                .collect(),
        )
    })
    .flatten()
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
    )
    .size(ButtonSize::Md);
    let create = ui.app.may(&core.server, Permission::CreateInvite).then(|| {
        button(
            "invites-create",
            tr("server_settings.people.create_invite_link"),
            ButtonKind::Primary,
            Some(ui.handle.send(|| Action::Invites(InviteInput::Create))),
        )
        .size(ButtonSize::Md)
    });
    line()
        .child(
            div()
                .flex_1()
                .child(note(ui, words).font_weight(FontWeight::MEDIUM)),
        )
        .child(security)
        .children(create)
        .into_any_element()
}

fn headings(ui: Ui<'_>) -> AnyElement {
    let ink = ui.ink(|theme| theme.text);
    let half = INVITE_GAP / 2.0;
    let cells = INVITE_COLUMNS
        .iter()
        .enumerate()
        .map(|(index, &(words, share))| {
            let mut cell = div().flex().items_center().flex_basis(px(0.0));
            cell.style().flex_grow = Some(f32::from(share));
            cell.style().flex_shrink = Some(1.0);
            let cell = match index {
                0 | 1 => cell,
                4 => cell.ml(px(half)),
                _ => cell.mx(px(half)),
            };
            cell.text_size(px(metrics::TEXT_SIZE))
                .line_height(px(metrics::NAV_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(ink)
                .whitespace_nowrap()
                .child(tr(words))
                .into_any_element()
        });
    div()
        .flex()
        .flex_row()
        .items_center()
        .w_full()
        .children(cells)
        .child(div().flex_none().w(px(REVOKE_SLOT)))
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
            rows(&env, range, window, cx)
        },
    )
    .into_any_element()
}

pub(crate) fn invites_page(ui: Ui<'_>, core: &ServerSettings, page: &InvitesPage) -> AnyElement {
    let mut parts = stack()
        .flex_1()
        .min_h_0()
        .gap(px(metrics::SPACE_SM))
        .child(
            stack()
                .gap(px(metrics::SPACE_XS))
                .child(title(ui, tr("common.invites")))
                .child(heading(
                    ui,
                    tr("server_settings.people.create_an_invite_link_anyone_can_use_to"),
                )),
        )
        .child(
            div()
                .pt(px(metrics::SPACE_LG))
                .pb(px(metrics::SPACE_SM))
                .child(actions(ui, core, page)),
        );
    if !page.invites.is_empty() {
        parts = parts
            .child(headings(ui))
            .child(list(ui, page.invites.len(), counting(page)));
    }
    parts.into_any_element()
}
