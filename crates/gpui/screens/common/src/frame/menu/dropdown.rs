use gpui::{
    AnyElement, App, ClickEvent, IntoElement, ParentElement, Pixels, Point, WeakEntity, Window,
};
use selixyyap_gpui_kit::{Icon, Menu, MenuItem, Popout};

use super::{MenuHost, Pick};
use crate::ui::Ui;

pub struct Dropdown {
    at: Point<Pixels>,
    groups: Vec<Vec<Pick>>,
}

impl Dropdown {
    pub fn new(at: Point<Pixels>, picks: Vec<Pick>) -> Self {
        Self::grouped(at, vec![picks])
    }

    pub fn grouped(at: Point<Pixels>, groups: Vec<Vec<Pick>>) -> Self {
        let groups = groups
            .into_iter()
            .filter(|group| !group.is_empty())
            .collect();
        Self { at, groups }
    }
}

fn close<S: MenuHost + 'static>(screen: &WeakEntity<S>, cx: &mut App) {
    screen
        .update(cx, |screen, cx| {
            screen.close_menu();
            cx.notify();
        })
        .ok();
}

fn item<S: MenuHost + 'static>(
    screen: &WeakEntity<S>,
    id: (&'static str, usize),
    pick: &Pick,
) -> MenuItem {
    let action = pick.action.clone();
    let screen = screen.clone();
    let press = move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
        close(&screen, cx);
        action(event, window, cx);
    };
    let item = MenuItem::new(id, pick.label.clone())
        .disabled(pick.disabled)
        .on_click(press);
    let item = match (pick.icon, pick.chosen) {
        (Some(icon), chosen) => item.icon(icon).current(chosen),
        (None, true) => item.icon(Icon::Check),
        (None, false) => item,
    };
    if pick.danger { item.danger() } else { item }
}

pub fn dropdown<S: MenuHost + 'static>(ui: Ui<'_, S>, open: &Dropdown) -> AnyElement {
    let screen = ui.handle.screen();
    let dismiss = {
        let screen = screen.clone();
        move |_: &mut Window, cx: &mut App| close(&screen, cx)
    };
    let mut menu = Menu::new("settings-menu");
    let mut index = 0;
    for (group, picks) in open.groups.iter().enumerate() {
        if group > 0 {
            menu = menu.separator();
        }
        for pick in picks {
            menu = menu.item(item(&screen, ("settings-pick", index), pick));
            index += 1;
        }
    }
    Popout::new("settings-dropdown", open.at)
        .bare()
        .on_dismiss(dismiss)
        .child(menu)
        .into_any_element()
}
