use gpui::{Context, Window};

use crate::{EraseText, MoveCursor, SelectAllText, TextInput, TextMotion};

impl TextInput {
    pub(crate) fn move_cursor(
        &mut self,
        action: &MoveCursor,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let vertical = matches!(action.motion, TextMotion::Up | TextMotion::Down);
        if vertical && !self.is_multiline() {
            cx.propagate();
            return;
        }
        if !vertical {
            self.goal = None;
        }
        let collapsing = !action.select && !self.selected.is_empty();
        let target = match action.motion {
            TextMotion::Left if collapsing => self.selected.start,
            TextMotion::Right if collapsing => self.selected.end,
            motion => self.target(motion),
        };
        if action.select {
            self.select_to(target, cx);
        } else {
            self.move_to(target, cx);
        }
    }

    pub(crate) fn erase(
        &mut self,
        action: &EraseText,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let range = if self.selected.is_empty() {
            let from = self.cursor();
            let to = self.target(action.motion);
            from.min(to)..from.max(to)
        } else {
            self.selected.clone()
        };
        self.replace(range, "", cx);
    }

    pub(crate) fn select_everything(
        &mut self,
        _: &SelectAllText,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.select_all(cx);
    }
}
