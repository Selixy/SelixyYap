use gpui::{App, MouseDownEvent, Window};

use crate::select::{handle::Selection, model::Grain};

impl Selection {
    pub(super) fn press(&self, event: &MouseDownEvent, window: &mut Window, cx: &mut App) {
        let mut state = self.state.borrow_mut();
        state.grain = Grain::of(event.click_count);
        let Some(unit) = state.unit_at(event.position) else {
            drop(state);
            self.clear(cx);
            return;
        };
        let extend = event.modifiers.shift && state.anchor.is_some();
        if !extend {
            state.anchor = Some(unit.clone());
        }
        state.head = Some(unit);
        state.dragging = true;
        state.pointer = event.position;
        let grabbed = extend || state.grain != Grain::Char;
        drop(state);
        self.changed(grabbed, window, cx);
    }

    pub(super) fn release(&self, cx: &mut App) {
        let was = std::mem::take(&mut self.state.borrow_mut().dragging);
        if was {
            self.publish(cx);
        }
    }
}
