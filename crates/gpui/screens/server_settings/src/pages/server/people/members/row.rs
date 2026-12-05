// Une ligne de la liste des membres : nom, dates, façon de rejoindre, rôles et signaux.

use gpui::{
    AnyElement, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_core::{
    application::Action,
    chat::{ListedMember, ServerRole},
};
use selixyyap_gpui_kit::{Glyph, Icon, Tooltip, metrics};
use selixyyap_server_settings::{
    DISCORD_EPOCH, JOIN_COLUMN, MEMBER_COLUMNS, Signal, ago, join_method, name_colour, signals,
};

use crate::common::{Ui, avatar, line};
use super::check::member_check;
use crate::pages::server::people::table::{ROW, column, columns, role_chip, text_cell};

const FACE: f32 = 32.0;
const SIGNAL_SLOTS: usize = 4;

fn name_cell(ui: Ui<'_>, index: usize, listed: &ListedMember, roles: &[ServerRole]) -> AnyElement {
    let person = &listed.person;
    let ink = name_colour(listed, roles).map_or_else(
        || ui.ink(|theme| theme.text),
        |colour| gpui::rgb(colour).into(),
    );
    let face = avatar(
        ui,
        ("member-face", index),
        (&person.avatar, &person.name),
        FACE,
    );
    let username = person.username.as_ref().map(|username| {
        div()
            .truncate()
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .text_color(ui.ink(|theme| theme.secondary))
            .child(username.clone())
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
                .text_color(ink)
                .child(person.name.clone()),
        )
        .children(username);
    column(MEMBER_COLUMNS[0].1)
        .child(line().child(face).child(names))
        .into_any_element()
}

fn signal_cell(ui: Ui<'_>, index: usize, listed: &ListedMember, now: u64) -> AnyElement {
    let marks = signals(listed, now)
        .into_iter()
        .enumerate()
        .map(|(slot, (kind, tip))| {
            let (icon, ink) = match kind {
                Signal::Dms => (Icon::MessageCircle, ui.ink(|theme| theme.muted)),
                Signal::TimedOut => (Icon::Clock, ui.ink(|theme| theme.danger)),
                Signal::Spam => (Icon::TriangleAlert, ui.ink(|theme| theme.danger)),
                Signal::Quarantined => (Icon::Shield, ui.ink(|theme| theme.muted)),
            };
            div()
                .id(("member-signal", index * SIGNAL_SLOTS + slot))
                .child(Glyph::new(icon).size(metrics::ICON_SMALL).color(ink))
                .tooltip(Tooltip::text(tip))
        });
    column(MEMBER_COLUMNS[5].1)
        .gap(px(metrics::SPACE_XXS))
        .children(marks)
        .into_any_element()
}

pub(super) fn member_row(
    ui: Ui<'_>,
    index: usize,
    listed: &ListedMember,
    (roles, join, now): (&[ServerRole], bool, u64),
) -> AnyElement {
    let person = &listed.person;
    let created = person
        .id
        .parse::<u64>()
        .map_or(now, |id| (id >> 22) + DISCORD_EPOCH);
    let (size, secondary) = (metrics::SMALL_TEXT_SIZE, ui.ink(|theme| theme.secondary));
    let mut cells = vec![
        member_check(ui, index, &person.id),
        name_cell(ui, index, listed, roles),
        text_cell(
            ago(now.saturating_sub(listed.joined) / 1000, false),
            (size, secondary),
            MEMBER_COLUMNS[1].1,
        ),
        text_cell(
            ago(now.saturating_sub(created) / 1000, true),
            (size, secondary),
            MEMBER_COLUMNS[2].1,
        ),
    ];
    if join {
        let (words, unknown) = join_method(&listed.joined_by);
        let ink = if unknown {
            ui.ink(|theme| theme.muted)
        } else {
            ui.ink(|theme| theme.text)
        };
        cells.push(text_cell(words, (size, ink), MEMBER_COLUMNS[JOIN_COLUMN].1));
    }
    cells.push(
        column(MEMBER_COLUMNS[4].1)
            .children(role_chip(ui, &listed.roles, roles))
            .into_any_element(),
    );
    cells.push(signal_cell(ui, index, listed, now));
    let user = person.id.clone();
    let open = ui.handle.send(move || Action::ShowProfile {
        user: user.clone(),
        large: true,
    });
    let hover = ui.ink(|theme| theme.row_hover);
    columns(cells, None)
        .id(("member", index))
        .h(px(ROW))
        .rounded(px(metrics::RADIUS_SM))
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .on_click(open)
        .into_any_element()
}
