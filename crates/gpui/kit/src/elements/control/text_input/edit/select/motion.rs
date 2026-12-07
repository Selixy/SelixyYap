use gpui::{Pixels, point, px};

use super::{
    boundaries::{next_word, previous_word},
    emoji::{step_left, step_right},
};
use crate::TextInput;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextMotion {
    Left,
    Right,
    WordLeft,
    WordRight,
    Up,
    Down,
    LineStart,
    LineEnd,
    Start,
    End,
}

impl TextInput {
    pub(crate) fn target(&mut self, motion: TextMotion) -> usize {
        let (text, cursor) = (self.content.as_str(), self.cursor());
        let goal = self.goal.take();
        match motion {
            TextMotion::Left => step_left(text, cursor),
            TextMotion::Right => step_right(text, cursor),
            TextMotion::WordLeft => previous_word(text, cursor),
            TextMotion::WordRight => next_word(text, cursor),
            TextMotion::Up => self.row_target(-1.0, goal),
            TextMotion::Down => self.row_target(1.0, goal),
            TextMotion::LineStart => self.edge_target(px(0.)),
            TextMotion::LineEnd => self.edge_target(Pixels::MAX),
            TextMotion::Start => 0,
            TextMotion::End => text.len(),
        }
    }

    fn row_target(&mut self, rows: f32, goal: Option<Pixels>) -> usize {
        let layout = &self.view.layout;
        if layout.is_empty() {
            return self.cursor();
        }
        let here = layout.point_for_index(self.cursor());
        let column = goal.unwrap_or(here.x);
        let middle = here.y + layout.line_height() * (rows + 0.5);
        let target = layout.index_for_point(point(column, middle));
        self.goal = Some(column);
        target
    }

    fn edge_target(&self, x: Pixels) -> usize {
        let layout = &self.view.layout;
        if layout.is_empty() {
            return self.cursor();
        }
        let here = layout.point_for_index(self.cursor());
        layout.index_for_point(point(x, here.y + layout.line_height() * 0.5))
    }
}
