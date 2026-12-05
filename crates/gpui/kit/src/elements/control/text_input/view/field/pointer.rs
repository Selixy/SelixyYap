use gpui::{Context, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Window};

use super::bar::top_center;
use crate::{TextInput, elements::control::text_input::edit::word_around};

impl TextInput {
    fn index_at(&self, position: Point<Pixels>) -> usize {
        self.view
            .layout
            .index_for_point(position - self.view.origin)
    }

    pub(super) fn press(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        window.focus(&self.focus);
        self.goal = None;
        self.format.picking = true;
        let index = self.index_at(event.position);
        match event.click_count {
            2 => {
                let word = word_around(&self.content, index);
                self.move_to(word.start, cx);
                self.select_to(word.end, cx);
            }
            3.. => self.select_all(cx),
            _ => {
                self.selecting = true;
                if event.modifiers.shift {
                    self.select_to(index, cx);
                } else {
                    self.move_to(index, cx);
                }
            }
        }
    }

    pub(super) fn drag(
        &mut self,
        event: &MouseMoveEvent,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.selecting && event.dragging() {
            self.select_to(self.index_at(event.position), cx);
        }
    }

    pub(super) fn release(
        &mut self,
        _: &MouseUpEvent,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.selecting = false;
        if std::mem::take(&mut self.format.picking) {
            self.format.at =
                (self.format.enabled && !self.selected.is_empty()).then(|| top_center(self));
            cx.notify();
        }
    }
}
