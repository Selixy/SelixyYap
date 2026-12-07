use std::{cell::Cell, rc::Rc};

use gpui::{
    App, Bounds, DispatchPhase, Hsla, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Window,
    fill, px,
};

use super::{
    ScrollSource,
    geometry::{thumb, track},
};
use crate::{Scrollbar, metrics};

pub(in crate::layout::scroll) struct Ink {
    pub(in crate::layout::scroll) thumb: Hsla,
    pub(in crate::layout::scroll) track: Option<Hsla>,
}

#[derive(Clone, Default)]
pub(in crate::layout::scroll) struct Grip {
    grab: Rc<Cell<Option<Pixels>>>,
    hover: Rc<Cell<bool>>,
}

pub(in crate::layout::scroll) fn paint_bar(
    kind: Scrollbar,
    source: ScrollSource,
    grip: Grip,
    area: Bounds<Pixels>,
    ink: Ink,
    window: &mut Window,
) {
    let track = track(kind, area);
    let Some(thumb) = thumb(kind, &source, track) else {
        return;
    };
    if let Some(ground) = ink.track {
        let shown = track.inset(px(metrics::SCROLLBAR_AUTO_INSET));
        window.paint_quad(fill(shown, ground).corner_radii(shown.size.width / 2.));
    }
    let hovered = area.contains(&window.mouse_position());
    grip.hover.set(hovered);
    if rests_hidden(kind) {
        watch_hover(grip.hover.clone(), area, window);
    }
    if !rests_hidden(kind) || hovered || grip.grab.get().is_some() {
        let radius = thumb.shown.size.width / 2.;
        window.paint_quad(fill(thumb.shown, ink.thumb).corner_radii(radius));
    }
    press(source.clone(), grip.grab.clone(), track, thumb.hit, window);
    drag(source, grip.grab, track, thumb.hit.size.height, window);
}

fn rests_hidden(kind: Scrollbar) -> bool {
    matches!(
        kind,
        Scrollbar::ThinFade | Scrollbar::AutoThemed | Scrollbar::AutoFade
    )
}

fn watch_hover(hover: Rc<Cell<bool>>, area: Bounds<Pixels>, window: &mut Window) {
    let view = window.current_view();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx: &mut App| {
        if phase == DispatchPhase::Bubble && area.contains(&event.position) != hover.get() {
            hover.set(!hover.get());
            cx.notify(view);
        }
    });
}

fn press(
    source: ScrollSource,
    grab: Rc<Cell<Option<Pixels>>>,
    track: Bounds<Pixels>,
    thumb: Bounds<Pixels>,
    window: &mut Window,
) {
    let view = window.current_view();
    window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx: &mut App| {
        if phase != DispatchPhase::Bubble || !track.contains(&event.position) {
            return;
        }
        if thumb.contains(&event.position) {
            grab.set(Some(event.position.y - thumb.top()));
            source.grabbed(true);
        } else {
            let page = track.size.height;
            let step = if event.position.y < thumb.top() {
                -page
            } else {
                page
            };
            source.travel(source.travelled() + step);
        }
        cx.stop_propagation();
        cx.notify(view);
    });
}

fn drag(
    source: ScrollSource,
    grab: Rc<Cell<Option<Pixels>>>,
    track: Bounds<Pixels>,
    height: Pixels,
    window: &mut Window,
) {
    let view = window.current_view();
    let released = grab.clone();
    let let_go = source.clone();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx: &mut App| {
        let room = track.size.height - height;
        let Some(held) = grab.get() else {
            return;
        };
        if phase != DispatchPhase::Bubble || !event.dragging() || room <= Pixels::ZERO {
            return;
        }
        let travelled = ((event.position.y - held - track.top()) / room).clamp(0., 1.);
        source.travel(source.hidden() * travelled);
        cx.notify(view);
    });
    window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx: &mut App| {
        if released.take().is_some() {
            let_go.grabbed(false);
            cx.notify(view);
        }
    });
}
