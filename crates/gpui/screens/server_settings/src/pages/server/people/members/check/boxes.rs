use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_gpui_kit::metrics;

use crate::common::{Ui, checkbox};

pub(crate) fn member_check(ui: Ui<'_>, index: usize, user: &str) -> AnyElement {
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
    check_slot(("member-check", index), small_check(ui, chosen), press)
}

pub(crate) fn all_check(ui: Ui<'_>, users: Vec<String>) -> AnyElement {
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
    check_slot("members-check-all", small_check(ui, chosen), press)
}

fn small_check(ui: Ui<'_>, chosen: bool) -> Div {
    checkbox(ui, chosen, false)
        .size(px(metrics::TABLE_CHECK_SIDE))
        .border(px(metrics::BORDER))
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
        .pl(px(metrics::SPACE_XS))
        .cursor_pointer()
        .on_click(press)
        .child(mark)
        .into_any_element()
}
