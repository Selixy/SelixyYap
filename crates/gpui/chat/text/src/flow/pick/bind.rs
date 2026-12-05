use std::{ops::Range, rc::Rc};

use gpui::{Bounds, Hsla, Pixels, Window, fill, px};
use selixyyap_chat_core::{BlockKey, Flow, Selection};

use crate::flow::paint::Placed;

const BREAK_WIDTH: f32 = 0.22;

#[derive(Clone)]
pub(crate) struct Bind {
    pub(crate) select: Selection,
    pub(crate) key: BlockKey,
}

impl Bind {
    pub(crate) fn enroll(&self, placed: &Rc<Placed>, bounds: Bounds<Pixels>) {
        let flow: Rc<dyn Flow> = placed.clone();
        self.select.register(self.key.clone(), bounds, flow);
    }

    pub(crate) fn range(&self, placed: &Placed) -> Option<(Range<usize>, bool)> {
        self.select.range_for(&self.key, placed.text.len())
    }
}

pub(crate) fn highlight(placed: &Placed, ink: Hsla, window: &mut Window) {
    let Some((range, more)) = placed.bind.as_ref().and_then(|bind| bind.range(placed)) else {
        return;
    };
    let ends_line = more || placed.text[..range.end].ends_with('\n');
    let slots = placed.slots(range);
    let last = slots.len().saturating_sub(1);
    for (index, slot) in slots.iter().enumerate() {
        let mut row = slot.row;
        if index < last || ends_line {
            row.size.width += px(f32::from(row.size.height) * BREAK_WIDTH);
        }
        window.paint_quad(fill(row, ink));
    }
}
