use gpui::{Context, Pixels, Point, Window};

use super::{
    FormatText, TextMark,
    toggle::{is_on, toggled},
};
use crate::{TextInput, TextInputEvent};

#[derive(Default)]
pub(crate) struct FormatState {
    pub(crate) enabled: bool,
    pub(crate) at: Option<Point<Pixels>>,
    pub(crate) picking: bool,
}

impl TextInput {
    pub fn formatting(mut self) -> Self {
        self.format.enabled = true;
        self
    }

    pub fn is_marked(&self, mark: TextMark) -> bool {
        !self.selected.is_empty() && is_on(&self.content, &self.selected, mark)
    }

    pub fn format(&mut self, mark: TextMark, cx: &mut Context<'_, Self>) {
        if !self.format.enabled || self.selected.is_empty() {
            return;
        }
        let edited = toggled(&self.content, &self.selected, mark);
        self.content = edited.text;
        self.selected = edited.selection;
        self.reversed = false;
        self.marked = None;
        self.goal = None;
        cx.emit(TextInputEvent::Changed);
        cx.notify();
    }

    pub(crate) fn format_selection(
        &mut self,
        action: &FormatText,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.format.enabled {
            self.format(action.mark, cx);
        } else {
            cx.propagate();
        }
    }

    pub(crate) fn hide_format_bar(&mut self) {
        self.format.at = None;
    }
}
