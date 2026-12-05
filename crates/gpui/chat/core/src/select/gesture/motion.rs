use gpui::{App, Pixels, Point, Window};

use crate::select::handle::Selection;

impl Selection {
    pub(super) fn changed(&self, grab: bool, window: &mut Window, cx: &mut App) {
        let view = self.state.borrow().view;
        if let Some(view) = view {
            cx.notify(view);
        }
        if grab && !self.is_empty() {
            self.focus(window);
        }
    }

    pub(super) fn follow(&self, window: &mut Window, cx: &mut App) {
        let moved = {
            let mut state = self.state.borrow_mut();
            let Some(unit) = state.unit_at(state.pointer) else {
                return;
            };
            let same = state.head.as_ref().is_some_and(|head| head.matches(&unit));
            if !same {
                state.head = Some(unit);
            }
            !same
        };
        if moved {
            self.changed(true, window, cx);
        }
    }

    pub(super) fn drag(&self, position: Point<Pixels>, window: &mut Window, cx: &mut App) {
        {
            let mut state = self.state.borrow_mut();
            if !state.dragging {
                return;
            }
            state.pointer = position;
        }
        self.follow(window, cx);
    }
}
