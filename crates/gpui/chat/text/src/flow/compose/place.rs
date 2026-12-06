use std::ops::Range;

use gpui::Window;
use selixyyap_markdown::{PlaceIcon, Run};

use super::{Composed, Content, Inset, width_of};
use crate::inline::{Pen, place_width};

const DOT: &str = ".";
const TICK: &str = "'";
const TICKS: usize = 4;

fn fitted(target: f32, dot: f32, tick: f32) -> String {
    let (dots, ticks) = (0..=TICKS)
        .map(|ticks| {
            let rest = target - ticks as f32 * tick;
            let dots = (rest / dot).round().max(0.0) as usize;
            let error = (dots as f32 * dot + ticks as f32 * tick - target).abs();
            (dots, ticks, error)
        })
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(dots, ticks, _)| (dots, ticks))
        .unwrap_or_default();
    format!("{}{}", DOT.repeat(dots), TICK.repeat(ticks))
}

impl Composed {
    pub(crate) fn push_place(
        &mut self,
        icon: PlaceIcon,
        run: &Run,
        pen: &Pen,
        window: &Window,
    ) -> Range<usize> {
        let room = fitted(
            place_width(icon, pen.size),
            width_of(DOT, pen, window),
            width_of(TICK, pen, window),
        );
        let range = self.push(&room, pen.blank(room.len()));
        self.insets.push(Inset {
            range: range.clone(),
            content: Content::Place {
                icon,
                size: pen.size,
                ink: pen.ink_of(run),
            },
        });
        range
    }
}
