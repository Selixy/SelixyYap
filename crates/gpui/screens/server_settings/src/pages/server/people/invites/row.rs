// Une ligne de la liste des invitations : invitant, code, utilisations, compte à rebours et rôles.

use gpui::{
    AnyElement, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString, Styled,
    div, px,
};
use selixyyap_core::{
    application::{Action, InviteInput},
    chat::{ServerInvite, ServerRole},
    clock,
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, metrics};
use selixyyap_server_settings::{INVITE_COLUMNS, countdown};

use crate::{
    common::{Ui, avatar, line, reveal},
    pages::server::people::table::{ROW, column, columns, role_chip, text_cell},
};

const FACE: f32 = 24.0;

fn who(ui: Ui<'_>, index: usize, listed: &ServerInvite) -> AnyElement {
    let (name, picture) = listed.inviter.as_ref().map_or(("", ""), |inviter| {
        (
            inviter.username.as_deref().unwrap_or(&inviter.name),
            inviter.avatar.as_str(),
        )
    });
    let names = div()
        .flex()
        .flex_col()
        .min_w_0()
        .child(
            div()
                .truncate()
                .text_size(px(metrics::TEXT_SIZE))
                .font_weight(FontWeight::SEMIBOLD)
                .child(SharedString::from(name.to_owned())),
        )
        .child(
            div()
                .truncate()
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .text_color(ui.ink(|theme| theme.secondary))
                .child(SharedString::from(listed.channel.clone())),
        );
    column(INVITE_COLUMNS[0].1)
        .child(
            line()
                .child(avatar(ui, ("invite-face", index), (picture, name), FACE))
                .child(names),
        )
        .into_any_element()
}

fn revoke(ui: Ui<'_>, index: usize, listed: &ServerInvite, group: &SharedString) -> AnyElement {
    let code = listed.code.clone();
    let press = ui
        .handle
        .send(move || Action::Invites(InviteInput::Revoke(code.clone())));
    reveal(
        group,
        IconButton::new(("invite-revoke", index), Icon::X)
            .size(ButtonSize::Sm)
            .tooltip(tr("common.remove"))
            .on_click(press),
    )
    .into_any_element()
}

pub(super) fn invite_row(
    ui: Ui<'_>,
    index: usize,
    listed: &ServerInvite,
    (roles, paused): (&[ServerRole], bool),
) -> AnyElement {
    let uses = if listed.max_uses > 0 {
        format!("{}/{}", listed.uses, listed.max_uses)
    } else {
        listed.uses.to_string()
    };
    let size = metrics::SMALL_TEXT_SIZE;
    let ink = ui.ink(|theme| theme.text);
    let cells = vec![
        who(ui, index, listed),
        text_cell(listed.code.clone(), (size, ink), INVITE_COLUMNS[1].1),
        text_cell(uses, (size, ink), INVITE_COLUMNS[2].1),
        text_cell(
            countdown(listed.expires, clock::now_ms() / 1000),
            (size, ink),
            INVITE_COLUMNS[3].1,
        ),
        column(INVITE_COLUMNS[4].1)
            .children(role_chip(ui, &listed.roles, roles))
            .into_any_element(),
    ];
    let group = SharedString::from(format!("invite-{index}"));
    let end = revoke(ui, index, listed, &group);
    let hover = ui.ink(|theme| theme.row_hover);
    let row = columns(cells, Some(end))
        .id(("invite", index))
        .group(group)
        .h(px(ROW))
        .rounded(px(metrics::RADIUS_SM))
        .hover(move |style| style.bg(hover));
    if paused {
        row.opacity(metrics::MUTED_OPACITY).into_any_element()
    } else {
        row.into_any_element()
    }
}
