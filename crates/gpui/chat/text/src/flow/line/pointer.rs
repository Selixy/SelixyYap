use std::rc::Rc;

use gpui::{CursorStyle, DispatchPhase, Hitbox, MouseMoveEvent, Pixels, Point, Window};

use crate::flow::paint::Placed;

impl Placed {
    pub(crate) fn link_at(&self, position: Point<Pixels>) -> Option<usize> {
        let index = self.layout.index_for_position(position).ok()?;
        self.spans
            .iter()
            .position(|span| span.link.is_some() && span.range.contains(&index))
    }

    pub(crate) fn hovered(&self, hitbox: &Hitbox, window: &Window) -> Option<usize> {
        hitbox
            .is_hovered(window)
            .then(|| self.link_at(window.mouse_position()))
            .flatten()
    }

    pub(crate) fn watch(self: Rc<Self>, hitbox: Hitbox, window: &mut Window) {
        let shown = self.hovered(&hitbox, window);
        if shown.is_some() {
            window.set_cursor_style(CursorStyle::PointingHand, &hitbox);
        }
        let view = window.current_view();
        window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, cx| {
            if phase == DispatchPhase::Bubble && self.hovered(&hitbox, window) != shown {
                cx.notify(view);
            }
        });
    }
}
