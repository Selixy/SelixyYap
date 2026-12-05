// A menu entry that opens a second menu beside it while the pointer stays on it.
use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, Entity, IntoElement, ParentElement, Styled, div, px, relative,
};

use super::Menu;
use crate::{Dismiss, MenuItem, metrics};

pub(super) type Open = Entity<Option<ElementId>>;

pub(super) fn watching(mut item: MenuItem, open: &Open) -> MenuItem {
    if item.hover.is_none() {
        let state = open.clone();
        item.hover = Some(Rc::new(move |over, _, cx| {
            if *over {
                state.update(cx, |open, cx| {
                    *open = None;
                    cx.notify();
                });
            }
        }));
    }
    item
}

pub(super) fn parent(
    mut item: MenuItem,
    sub: Vec<MenuItem>,
    open: &Open,
    dismiss: Option<&Dismiss>,
    cx: &App,
) -> AnyElement {
    let id = item.id.clone();
    let shown = open.read(cx).as_ref() == Some(&id);
    let (state, mine) = (open.clone(), id.clone());
    item.hover = Some(Rc::new(move |over, _, cx| {
        if *over {
            state.update(cx, |open, cx| {
                *open = Some(mine.clone());
                cx.notify();
            });
        }
    }));
    let mut menu = Menu::new(ElementId::from((id, "sub")));
    menu.dismiss = dismiss.cloned();
    let menu = sub
        .into_iter()
        .fold(menu, Menu::item)
        .min_w(px(metrics::MENU_SUBMENU_MIN_WIDTH));
    let beside = div()
        .absolute()
        .top(px(-(metrics::SPACE_XS + metrics::BORDER)))
        .left(relative(1.))
        .ml(px(metrics::MENU_SUBMENU_GAP))
        .child(menu);
    div()
        .relative()
        .flex()
        .flex_col()
        .child(item)
        .children(shown.then_some(beside))
        .into_any_element()
}
