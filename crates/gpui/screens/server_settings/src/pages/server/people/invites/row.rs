// Une ligne de la liste des invitations : invitant, code, utilisations, compte à rebours et rôles.

use gpui::{
    AnyElement, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString, Styled,
    div, prelude::FluentBuilder, px,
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
    pages::server::people::table::{column, role_chip},
};

const FACE: f32 = 24.0;
const ROW_HEIGHT: f32 = 62.0;
pub(super) const INVITE_GAP: f32 = 20.0;
pub(super) const REVOKE_SLOT: f32 = metrics::ICON_SMALL + metrics::SPACE_XS;

fn who(ui: Ui<'_>, index: usize, listed: &ServerInvite) -> AnyElement {
    let (name, picture) = listed.inviter.as_ref().map_or(("", ""), |inviter| {
        (inviter.name.as_str(), inviter.avatar.as_str())
    });
    let names = div()
        .flex()
        .flex_col()
        .min_w_0()
        .child(
            div()
                .truncate()
                .text_size(px(metrics::TEXT_SIZE))
                .font_weight(FontWeight::NORMAL)
                .child(SharedString::from(name.to_owned())),
        )
        .child(
            div()
                .truncate()
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .text_color(ui.ink(|theme| theme.text))
                .child(SharedString::from(listed.channel.clone())),
        );
    column(INVITE_COLUMNS[0].1)
        .mr(px(INVITE_GAP / 2.0))
        .child(
            line()
                .child(avatar(ui, ("invite-face", index), (picture, name), FACE))
                .child(names),
        )
        .into_any_element()
}

fn mono_cell(
    ui: Ui<'_>,
    words: String,
    mono: Option<&SharedString>,
    share: u16,
) -> AnyElement {
    column(share)
        .mx(px(INVITE_GAP / 2.0))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .text_color(ui.ink(|theme| theme.text))
        .when_some(mono.cloned(), |cell, family| cell.font_family(family))
        .child(div().min_w_0().truncate().child(words))
        .into_any_element()
}

fn revoke(ui: Ui<'_>, index: usize, listed: &ServerInvite, group: &SharedString) -> AnyElement {
    let code = listed.code.clone();
    let press = ui
        .handle
        .send(move || Action::Invites(InviteInput::Revoke(code.clone())));
    reveal(
        group,
        IconButton::new(("invite-revoke", index), Icon::CircleX)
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
    (roles, paused, mono): (&[ServerRole], bool, Option<&SharedString>),
) -> AnyElement {
    let uses = if listed.max_uses > 0 {
        format!("{}/{}", listed.uses, listed.max_uses)
    } else {
        listed.uses.to_string()
    };
    let group = SharedString::from(format!("invite-{index}"));
    let end = revoke(ui, index, listed, &group);
    let hover = ui.ink(|theme| theme.row_hover);
    let row = div()
        .flex()
        .flex_row()
        .items_center()
        .w_full()
        .id(("invite", index))
        .group(group)
        .h(px(ROW_HEIGHT))
        .border_b(px(metrics::BORDER))
        .border_color(ui.ink(|theme| theme.line))
        .hover(move |style| style.bg(hover))
        .child(who(ui, index, listed))
        .child(mono_cell(ui, listed.code.clone(), mono, INVITE_COLUMNS[1].1))
        .child(mono_cell(ui, uses, mono, INVITE_COLUMNS[2].1))
        .child(mono_cell(
            ui,
            countdown(listed.expires, clock::now_ms() / 1000),
            mono,
            INVITE_COLUMNS[3].1,
        ))
        .child(
            column(INVITE_COLUMNS[4].1)
                .mx(px(INVITE_GAP / 2.0))
                .children(role_chip(ui, &listed.roles, roles)),
        )
        .child(
            div()
                .flex()
                .flex_none()
                .justify_end()
                .w(px(REVOKE_SLOT))
                .child(end),
        );
    if paused {
        row.opacity(metrics::MUTED_OPACITY).into_any_element()
    } else {
        row.into_any_element()
    }
}
