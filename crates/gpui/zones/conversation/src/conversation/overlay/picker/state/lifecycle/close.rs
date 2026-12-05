use gpui::{Context, Focusable, Window};

use crate::conversation::overlay::picker::{Board, Picker};

impl Picker {
    pub(in crate::conversation::overlay::picker) fn dismiss(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if let Some(open) = &self.open {
            self.dismissed = Some((open.request.tab, window.mouse_position()));
        }
        self.close(window, cx);
    }

    pub(in crate::conversation::overlay::picker) fn close(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(open) = self.open.take() else {
            return;
        };
        self.leave(open.request.tab, cx);
        self.board = Board::default();
        self.shelf.clear(window, cx);
        let searching = self.search.focus_handle(cx).is_focused(window);
        if let Some(back) = open.back.filter(|_| searching) {
            window.focus(&back);
        }
        cx.notify();
    }
}
