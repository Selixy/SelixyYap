use gpui::Hsla;

use crate::{Theme, color, rgb_color};

const GROUND: u32 = 0x7d81b8;
const GROUND_ALPHA: f32 = 0.1245;
const EDGE: u32 = 0x908f98;
const EDGE_ALPHA: f32 = 0.2;

pub fn code_ground_color(theme: &Theme) -> Hsla {
    if theme.dark {
        rgb_color(GROUND).opacity(GROUND_ALPHA)
    } else {
        color(theme.panel)
    }
}

pub fn code_edge_color(theme: &Theme) -> Option<Hsla> {
    theme.dark.then(|| rgb_color(EDGE).opacity(EDGE_ALPHA))
}
