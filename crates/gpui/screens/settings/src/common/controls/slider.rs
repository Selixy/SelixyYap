use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, DispatchPhase, ElementId, Entity, Hitbox, HitboxBehavior,
    InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, Pixels, SharedString, Styled, Window, canvas, div, px, relative,
};
use selixyyap_gpui_kit::{color, metrics, plain_theme};

use crate::common::{Ui, setting_label};

const TRACK: f32 = 6.0;
const ROW: f32 = 18.0;
const KNOB: f32 = 12.0;

type Change = Rc<dyn Fn(u32, bool, &mut Window, &mut App)>;

#[derive(Default)]
struct Drag {
    active: bool,
    last: u32,
}

struct Track {
    bounds: Bounds<Pixels>,
    hitbox: Hitbox,
    drag: Entity<Drag>,
    most: u32,
    change: Change,
}

fn value_at(bounds: Bounds<Pixels>, x: Pixels, most: u32) -> u32 {
    let share = ((x - bounds.left()) / bounds.size.width).clamp(0.0, 1.0);
    (share * most as f32).round() as u32
}

fn listen(track: Track, window: &mut Window) {
    let Track {
        bounds,
        hitbox,
        drag,
        most,
        change,
    } = track;
    let (down_drag, down_change) = (drag.clone(), change.clone());
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
        if phase != DispatchPhase::Bubble
            || event.button != MouseButton::Left
            || !hitbox.is_hovered(window)
        {
            return;
        }
        let value = value_at(bounds, event.position.x, most);
        down_drag.update(cx, |drag, _| {
            *drag = Drag {
                active: true,
                last: value,
            };
        });
        down_change(value, false, window, cx);
        cx.stop_propagation();
    });
    let (move_drag, move_change) = (drag.clone(), change.clone());
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
        let Drag { active, last } = *move_drag.read(cx);
        if phase != DispatchPhase::Bubble || !active {
            return;
        }
        if event.pressed_button != Some(MouseButton::Left) {
            move_drag.update(cx, |drag, _| drag.active = false);
            move_change(last, true, window, cx);
            return;
        }
        let value = value_at(bounds, event.position.x, most);
        if value != last {
            move_drag.update(cx, |drag, _| drag.last = value);
            move_change(value, false, window, cx);
        }
    });
    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
        if phase != DispatchPhase::Bubble || !drag.read(cx).active {
            return;
        }
        drag.update(cx, |drag, _| drag.active = false);
        change(value_at(bounds, event.position.x, most), true, window, cx);
    });
}

pub(crate) fn slider_row(
    ui: Ui<'_>,
    label: impl Into<SharedString>,
    value: u32,
    most: u32,
    on_change: impl Fn(u32, bool, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let colors = plain_theme(ui.cx);
    let share = (value as f32 / most.max(1) as f32).clamp(0.0, 1.0);
    let label = label.into();
    let id = ElementId::Name(label.clone());
    let change: Change = Rc::new(on_change);

    let hit = canvas(
        move |bounds, window, cx| {
            let drag = window.use_keyed_state("drag", cx, |_, _| Drag::default());
            let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
            (hitbox, drag)
        },
        move |bounds, (hitbox, drag), window, _| {
            listen(
                Track {
                    bounds,
                    hitbox,
                    drag,
                    most,
                    change,
                },
                window,
            );
        },
    )
    .absolute()
    .size_full();

    let bar = div()
        .relative()
        .w_full()
        .h(px(TRACK))
        .rounded_full()
        .bg(color(colors.sunken))
        .child(
            div()
                .h_full()
                .w(relative(share))
                .rounded_full()
                .bg(color(colors.accent)),
        )
        .child(
            div()
                .absolute()
                .top(px((TRACK - KNOB) / 2.0))
                .left(relative(share))
                .ml(px(-KNOB / 2.0))
                .size(px(KNOB))
                .rounded_full()
                .bg(color(colors.text)),
        );

    div()
        .id(id)
        .flex()
        .flex_col()
        .w_full()
        .gap(px(metrics::SPACE_XXS))
        .child(setting_label(ui, label))
        .child(
            div()
                .relative()
                .flex()
                .items_center()
                .h(px(ROW))
                .cursor_pointer()
                .child(bar)
                .child(hit),
        )
        .into_any_element()
}
