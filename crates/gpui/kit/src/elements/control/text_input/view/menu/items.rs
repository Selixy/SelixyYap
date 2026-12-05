use gpui::{Context, Styled, WeakEntity, Window, transparent_black};

use super::{clipboard::clipboard, entries::items as entry_items};
use crate::{Menu, TextInput, TextMenu};

pub(super) fn leave(
    this: &WeakEntity<TextInput>,
    window: &mut Window,
    cx: &mut gpui::App,
    act: fn(&mut TextInput, &mut Window, &mut Context<'_, TextInput>),
) {
    this.update(cx, |input, cx| {
        input.close_menu(cx);
        act(input, window, cx);
        window.focus(&input.focus);
    })
    .ok();
}

pub(super) fn menu(input: &TextInput, labels: &TextMenu, cx: &mut Context<'_, TextInput>) -> Menu {
    let mut menu = Menu::new("text-menu-list");
    let mut groups = (labels.groups)(cx)
        .iter()
        .enumerate()
        .map(|(index, group)| entry_items(&format!("text-group-{index}"), group))
        .collect::<Vec<_>>();
    groups.push(clipboard(input, labels, cx));
    let mut first = true;
    for group in groups.into_iter().filter(|group| !group.is_empty()) {
        if !first {
            menu = menu.separator();
        }
        first = false;
        menu = group.into_iter().fold(menu, Menu::item);
    }
    menu.border_0().shadow_none().bg(transparent_black())
}
