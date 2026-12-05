use gpui::DispatchPhase;
use gpui::{
    Bounds, Div, HitboxBehavior, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Styled, canvas, div, px,
};

use crate::select::handle::Selection;

const EDGE_SPEED: f32 = 0.3;
const MAX_SPEED: f32 = 24.0;

fn overshoot(bounds: Bounds<Pixels>, y: Pixels) -> f32 {
    let (top, bottom): (f32, f32) = (bounds.top().into(), bounds.bottom().into());
    let y: f32 = y.into();
    let beyond = if y < top {
        y - top
    } else {
        (y - bottom).max(0.0)
    };
    (beyond * EDGE_SPEED).clamp(-MAX_SPEED, MAX_SPEED)
}

impl Selection {
    pub fn wrap(&self, list: impl IntoElement, scroll: impl Fn(Pixels) + 'static) -> Div {
        div()
            .relative()
            .size_full()
            .child(self.begin())
            .child(list)
            .child(self.end(scroll))
    }

    fn begin(&self) -> impl IntoElement + use<> {
        let (prepare, listen) = (self.clone(), self.clone());
        canvas(
            move |bounds, window, _| {
                let mut state = prepare.state.borrow_mut();
                state.blocks.clear();
                state.view = Some(window.current_view());
                window.insert_hitbox(bounds, HitboxBehavior::Normal)
            },
            move |bounds, hitbox, window, _| {
                let on_down = listen.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
                        return;
                    }
                    if hitbox.is_hovered(window) {
                        on_down.press(event, window, cx);
                    } else if !bounds.contains(&event.position) {
                        on_down.clear(cx);
                    }
                });
                let on_move = listen.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, _, window, cx| {
                    match event.pressed_button {
                        Some(MouseButton::Left) => on_move.drag(event.position, window, cx),
                        _ => on_move.release(cx),
                    }
                });
                let on_up = listen.clone();
                window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| on_up.release(cx));
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    fn end<F: Fn(Pixels) + 'static>(&self, scroll: F) -> impl IntoElement + use<F> {
        let pending = self.clone();
        canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                let (dragging, y) = {
                    let state = pending.state.borrow();
                    (state.dragging, state.pointer.y)
                };
                let step = overshoot(bounds, y);
                if dragging && step != 0.0 {
                    scroll(px(step));
                    window.request_animation_frame();
                }
                if dragging {
                    pending.follow(window, cx);
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}
