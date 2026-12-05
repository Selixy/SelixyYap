use gpui::{
    AnyElement, App, ClickEvent, IntoElement, ParentElement, Pixels, Point, WeakEntity, Window,
};
use selixyyap_gpui_kit::{Icon, Menu, MenuItem, Popout};

use super::{MenuHost, Pick};
use crate::ui::Ui;

pub struct Dropdown {
    at: Point<Pixels>,
    picks: Vec<Pick>,
}

impl Dropdown {
    pub fn new(at: Point<Pixels>, picks: Vec<Pick>) -> Self {
        Self { at, picks }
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

pub fn dropdown<S: MenuHost + 'static>(ui: Ui<'_, S>, open: &Dropdown) -> AnyElement {
    let screen = ui.handle.screen();
    let dismiss = {
        let screen = screen.clone();
        move |_: &mut Window, cx: &mut App| close(&screen, cx)
    };
    let menu =
        open.picks
            .iter()
            .enumerate()
            .fold(Menu::new("settings-menu"), |menu, (index, pick)| {
                let action = pick.action.clone();
                let screen = screen.clone();
                let press = move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
                    close(&screen, cx);
                    action(event, window, cx);
                };
                let item = MenuItem::new(("settings-pick", index), pick.label.clone())
                    .disabled(pick.disabled)
                    .on_click(press);
                let item = if pick.chosen {
                    item.icon(Icon::Check)
                } else {
                    item
                };
                menu.item(if pick.danger { item.danger() } else { item })
            });
    Popout::new("settings-dropdown", open.at)
        .bare()
        .on_dismiss(dismiss)
        .child(menu)
        .into_any_element()
}
