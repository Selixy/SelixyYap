// Une ligne de la liste des membres : nom, dates, façon de rejoindre, rôles et signaux.

use gpui::{
    AnyElement, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_core::{
    application::Action,
    chat::{JoinMethod, ListedMember, ServerRole},
};
use selixyyap_gpui_kit::{Glyph, Icon, Tooltip, border_subtle, color, metrics};
use selixyyap_server_settings::{
    DISCORD_EPOCH, JOIN_COLUMN, MEMBER_COLUMNS, Signal, ago, join_method, name_colour, signals,
};

use crate::common::{Ui, avatar, line};
use super::check::member_check;
use crate::pages::server::people::table::{code_chip, columns, fixed_column, role_chip, text_cell};

const FACE: f32 = 32.0;
const ROW_HEIGHT: f32 = 43.0;
const ROW_PADDING: f32 = 3.0;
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
            .text_color(ui.ink(|theme| theme.text))
            .child(username.clone())
    });
    let names = div()
        .flex()
        .flex_col()
        .min_w_0()
        .child(
            div()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .line_height(px(metrics::TINY_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(ink)
                .child(person.name.clone()),
        )
        .children(username);
    fixed_column(MEMBER_COLUMNS[0].1)
        .px(px(metrics::SPACE_XXS))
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
    fixed_column(MEMBER_COLUMNS[5].1)
        .px(px(metrics::SPACE_XXS))
        .gap(px(metrics::SPACE_XXS))
        .children(marks)
        .into_any_element()
}

fn join_cell(ui: Ui<'_>, joined: &JoinMethod) -> AnyElement {
    let share = MEMBER_COLUMNS[JOIN_COLUMN].1;
    if let JoinMethod::Invite(code) | JoinMethod::Vanity(code) = joined {
        return fixed_column(share)
            .px(px(metrics::SPACE_XXS))
            .child(code_chip(ui, code))
            .into_any_element();
    }
    let (words, unknown) = join_method(joined);
    let ink = if unknown {
        ui.ink(|theme| theme.muted)
    } else {
        ui.ink(|theme| theme.text)
    };
    text_cell(words, (metrics::SMALL_TEXT_SIZE, ink), share)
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
    let (size, plain) = (metrics::SMALL_TEXT_SIZE, ui.ink(|theme| theme.text));
    let mut cells = vec![
        member_check(ui, index, &person.id),
        name_cell(ui, index, listed, roles),
        text_cell(
            ago(now.saturating_sub(listed.joined) / 1000, false),
            (size, plain),
            MEMBER_COLUMNS[1].1,
        ),
        text_cell(
            ago(now.saturating_sub(created) / 1000, true),
            (size, plain),
            MEMBER_COLUMNS[2].1,
        ),
    ];
    if join {
        cells.push(join_cell(ui, &listed.joined_by));
    }
    cells.push(
        fixed_column(MEMBER_COLUMNS[4].1)
            .px(px(metrics::SPACE_XXS))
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
        .w(px(metrics::LAYER_TABLE_PAGE - metrics::SPACE_XS))
        .min_h(px(ROW_HEIGHT))
        .py(px(ROW_PADDING))
        .border_t_1()
        .border_color(color(border_subtle(ui.cx)))
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .on_click(open)
        .into_any_element()
}
