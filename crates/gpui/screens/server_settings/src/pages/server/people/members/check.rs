// Les cases à cocher des membres : une ligne, ou toute la page depuis l'en-tête.

use gpui::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_gpui_kit::metrics;

use crate::{
    common::{Ui, checkbox},
    root::ServerSettings,
};

impl ServerSettings {
    pub(crate) fn toggle_checked(&mut self, user: &str) {
        if !self.local.checked.remove(user) {
            self.local.checked.insert(user.to_owned());
        }
    }

    pub(crate) fn set_checked(&mut self, users: &[String], on: bool) {
        for user in users {
            if on {
                self.local.checked.insert(user.clone());
            } else {
                self.local.checked.remove(user);
            }
        }
    }
}

pub(super) fn member_check(ui: Ui<'_>, index: usize, user: &str) -> AnyElement {
    let chosen = ui.screen.local.checked.contains(user);
    let target = user.to_owned();
    let screen = ui.handle.screen();
    let press = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
        screen
            .update(cx, |screen, cx| {
                screen.toggle_checked(&target);
                cx.notify();
            })
            .ok();
    };
    check_slot(("member-check", index), checkbox(ui, chosen, false), press)
}

pub(super) fn all_check(ui: Ui<'_>, users: Vec<String>) -> AnyElement {
    let chosen = !users.is_empty()
        && users
            .iter()
            .all(|user| ui.screen.local.checked.contains(user));
    let screen = ui.handle.screen();
    let press = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
        screen
            .update(cx, |screen, cx| {
                screen.set_checked(&users, !chosen);
                cx.notify();
            })
            .ok();
    };
    check_slot("members-check-all", checkbox(ui, chosen, false), press)
}

fn check_slot(
    id: impl Into<ElementId>,
    mark: impl IntoElement,
    press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .w(px(metrics::TABLE_CHECK_WIDTH))
        .cursor_pointer()
        .on_click(press)
        .child(mark)
        .into_any_element()
}
