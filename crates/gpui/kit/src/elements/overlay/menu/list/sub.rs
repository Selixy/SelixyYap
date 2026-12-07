// A menu entry that opens a second menu beside it while the pointer stays on it.
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Corner, ElementId, Entity, IntoElement, ParentElement, Pixels, Point,
    Styled, anchored, canvas, div, prelude::FluentBuilder, px, relative,
};

use super::Menu;
use crate::{Dismiss, MenuItem, metrics};

#[derive(Default)]
pub(super) struct Sub {
    shown: Option<ElementId>,
    row: Bounds<Pixels>,
    menu: Bounds<Pixels>,
    leftward: bool,
    pub(super) deeper: Option<Open>,
}

pub(super) type Open = Entity<Sub>;

pub(super) fn covers(open: &Open, at: Point<Pixels>, cx: &App) -> bool {
    let sub = open.read(cx);
    let deeper = sub.deeper.as_ref();
    sub.shown.is_some()
        && (sub.menu.contains(&at) || deeper.is_some_and(|deeper| covers(deeper, at, cx)))
}

pub(super) fn watching(mut item: MenuItem, open: &Open) -> MenuItem {
    if item.hover.is_none() {
        let state = open.clone();
        item.hover = Some(Rc::new(move |over, _, cx| {
            if *over {
                state.update(cx, |open, cx| {
                    open.shown = None;
                    cx.notify();
                });
            }
        }));
    }
    item
}

fn measured(open: &Open, row: bool) -> AnyElement {
    let state = open.clone();
    let gap = px(metrics::MENU_SUBMENU_GAP);
    let room = px(metrics::MENU_SUBMENU_FLIP_MARGIN);
    canvas(
        move |bounds, window, cx| {
            state.update(cx, |sub, _| {
                if row {
                    sub.row = bounds;
                    return;
                }
                sub.menu = bounds;
                let edge = window.viewport_size().width - room;
                let leftward = sub.row.right() + gap + bounds.size.width > edge;
                if leftward != sub.leftward {
                    sub.leftward = leftward;
                    window.refresh();
                }
            });
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

fn beside(menu: Menu, open: &Open, cx: &App) -> AnyElement {
    let leftward = open.read(cx).leftward;
    let gap = px(metrics::MENU_SUBMENU_GAP);
    let corner = if leftward {
        Corner::TopRight
    } else {
        Corner::TopLeft
    };
    let measured_menu = div().relative().child(menu).child(measured(open, false));
    div()
        .absolute()
        .top(px(-(metrics::SPACE_XS + metrics::BORDER)))
        .when(leftward, |place| place.left(-gap))
        .when(!leftward, |place| place.left(relative(1.)).ml(gap))
        .child(
            anchored()
                .anchor(corner)
                .snap_to_window_with_margin(px(metrics::FLOATING_WINDOW_MARGIN))
                .child(measured_menu),
        )
        .into_any_element()
}

pub(super) fn parent(
    mut item: MenuItem,
    sub: Vec<MenuItem>,
    open: &Open,
    dismiss: Option<&Dismiss>,
    cx: &App,
) -> AnyElement {
    let id = item.id.clone();
    let shown = open.read(cx).shown.as_ref() == Some(&id);
    let (state, mine) = (open.clone(), id.clone());
    item.hover = Some(Rc::new(move |over, _, cx| {
        if *over {
            state.update(cx, |open, cx| {
                open.shown = Some(mine.clone());
                cx.notify();
            });
        }
    }));
    let mut menu = Menu::new(ElementId::from((id, "sub")));
    menu.dismiss = dismiss.cloned();
    menu.nested = true;
    menu.above = Some(open.clone());
    let menu = sub
        .into_iter()
        .fold(menu, Menu::item)
        .min_w(px(metrics::MENU_SUBMENU_MIN_WIDTH))
        .max_h(px(metrics::MENU_SUBMENU_MAX_HEIGHT));
    div()
        .relative()
        .flex()
        .flex_col()
        .child(item)
        .when(shown, |row| {
            row.child(measured(open, true))
                .child(beside(menu, open, cx))
        })
        .into_any_element()
}
