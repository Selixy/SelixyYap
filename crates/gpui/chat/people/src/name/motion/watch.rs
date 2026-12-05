use gpui::{App, Entity, IntoElement, MouseMoveEvent, SharedString, Styled, canvas, group_hitbox};

use super::Track;

fn sync(state: &Entity<Track>, hovered: bool, cx: &mut App) {
    state.update(cx, |state, cx| {
        if state.group(hovered) {
            cx.notify();
        }
    });
}

pub(crate) fn watch(group: SharedString, state: Entity<Track>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, _, window, cx| {
            let Some(zone) = group_hitbox(&group, cx) else {
                return;
            };
            sync(&state, zone.is_hovered(window), cx);
            let state = state.clone();
            window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, cx| {
                if phase.bubble() {
                    sync(&state, zone.is_hovered(window), cx);
                }
            });
        },
    )
    .absolute()
    .size_0()
}
