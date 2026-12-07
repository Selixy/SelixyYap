use gpui::{
    AnyElement, App, Div, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_chat::ChatContext;
use selixyyap_core::{
    application::{Action, Navigation},
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::{Separator, color, dwell, metrics, rgb_color, theme};
use selixyyap_gpui_session::Session;

use super::{
    add::{add_id, add_row},
    cell::{Cell, cell},
};
use crate::{
    common::dispatch,
    rail::{
        Rail,
        draw::{
            face::{FOLDER_RADIUS, FOLDER_SIDE, tile_face},
            tip::activity_rows,
        },
        model::{Group, Kind, Row, Tile},
    },
};

const DIVIDER_WIDTH: f32 = 32.0;
const GROUP_ALPHA: f32 = 0.12;
const GROUP_INSET: f32 = 4.0;
const GROUP_LEFT: f32 = 12.0;

fn group_ground(group: Group) -> Div {
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .left(px(GROUP_LEFT))
        .w(px(FOLDER_SIDE))
        .bg(rgb_color(group.tint).opacity(GROUP_ALPHA))
        .when(group.head, |ground| ground.rounded_t(px(FOLDER_RADIUS)))
        .when(group.last, |ground| ground.rounded_b(px(FOLDER_RADIUS)))
}

fn near(tile: &Tile) -> fn(String) -> Option<Action> {
    match tile.kind {
        Kind::Direct => |id| Some(Action::PrefetchHistory(id)),
        Kind::Server | Kind::Group(_) => |id| Some(Action::PrefetchServer(id)),
        Kind::Folder { .. } => |_| None,
    }
}

fn press(tile: &Tile) -> fn(String) -> Option<Action> {
    match tile.kind {
        Kind::Direct => |id| Some(Action::Open(id)),
        Kind::Server | Kind::Group(_) => |id| Some(Action::Navigate(Navigation::Server(id))),
        Kind::Folder { .. } => |_| None,
    }
}

fn tile_row(
    tile: &Tile,
    session: &Entity<Session>,
    view: &Entity<Rail>,
    chat: &ChatContext,
    cx: &App,
) -> AnyElement {
    let folder = matches!(tile.kind, Kind::Folder { .. });
    let open = matches!(tile.kind, Kind::Folder { open: true, .. });
    let mut marks = tile.marks;
    if open {
        marks.selected = false;
        marks.mentions = 0;
    }
    let tip: SharedString = if tile.unavailable {
        fill(tr("rail.unavailable_in_a_discord_outage"), &[&tile.name]).into()
    } else {
        tile.name.clone()
    };
    let id = format!("rail-{}", tile.id);
    let shown = Cell {
        hovered: view.read(cx).hovered_id() == Some(id.as_str()) && !view.read(cx).menu_open(),
        id: id.clone().into(),
        tip,
        rows: activity_rows(&tile.activity, chat, cx),
        side: if folder && tile.group.is_none() {
            FOLDER_SIDE
        } else {
            metrics::RAIL_ICON
        },
        inset: if tile.group.is_some() {
            GROUP_INSET
        } else {
            0.0
        },
        face: tile_face(tile, chat, cx),
        points: true,
        marks,
    };
    let (session, left, right) = (session.clone(), view.clone(), view.clone());
    let (action, place, menu) = (press(tile), tile.id.clone(), tile.id.clone());
    let watcher = view.clone();
    let (watching, ahead, target) = (session.clone(), near(tile), tile.id.clone());
    let row = cell(shown, cx)
        .on_hover(move |over, _, cx| {
            watcher.update(cx, |rail, cx| rail.hover(&id, *over, cx));
            let (watching, ahead, target) = (watching.clone(), ahead, target.clone());
            dwell(cx, target.clone().into(), *over, move |cx| {
                if let Some(action) = ahead(target) {
                    dispatch(&watching, action, cx);
                }
            });
        })
        .on_click(move |_, _, cx| match action(place.clone()) {
            Some(action) => dispatch(&session, action, cx),
            None => left.update(cx, |rail, cx| rail.toggle_folder(&place, cx)),
        })
        .on_mouse_down(MouseButton::Right, move |event, _, cx| {
            right.update(cx, |rail, cx| rail.open_menu(&menu, event.position, cx));
        });
    div()
        .w_full()
        .when(tile.group.is_some_and(|group| group.last), |row| {
            row.pb(px(metrics::SPACE_XS))
        })
        .when(tile.unavailable, |row| {
            row.opacity(metrics::DISABLED_OPACITY)
        })
        .child(
            div()
                .relative()
                .w_full()
                .children(tile.group.map(group_ground))
                .child(row),
        )
        .into_any_element()
}

pub(crate) fn rail_row(
    row: Option<&Row>,
    session: &Entity<Session>,
    view: &Entity<Rail>,
    chat: &ChatContext,
    cx: &App,
) -> AnyElement {
    match row {
        Some(Row::Tile(tile)) => tile_row(tile, session, view, chat, cx),
        Some(Row::Add) => {
            let hovered = view.read(cx).hovered_id() == Some(add_id());
            add_row(session, view, hovered, cx)
        }
        Some(Row::Divider) => div()
            .flex()
            .justify_center()
            .w_full()
            .pb(px(metrics::SPACE_XS))
            .child(
                Separator::horizontal()
                    .w(px(DIVIDER_WIDTH))
                    .bg(color(theme(cx).outline)),
            )
            .into_any_element(),
        None => div().into_any_element(),
    }
}
