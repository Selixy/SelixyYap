use gpui::Hsla;
use selixyyap_gpui_kit::{code_edge_color, code_ground_color, color};
use selixyyap_markdown::{Class, Ground, Run};

use crate::{
    Tone,
    inline::{Pen, own_ink, tint},
};

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Pill {
    pub(crate) color: Hsla,
    pub(crate) radius: f32,
    pub(crate) pad_x: f32,
    pub(crate) pad_y: f32,
    pub(crate) cover: bool,
    pub(crate) edge: Option<Hsla>,
}

pub(crate) fn ground(run: &Run, pen: &Pen) -> Option<Pill> {
    let theme = &pen.theme;
    let spec = Class::of(run).spec();
    let fill = match spec.ground {
        Ground::None => return None,
        Ground::Tint(_) if run.color == Some(Tone::Mention.rgb()) => pen.mention.ground,
        Ground::Tint(alpha) => tint(own_ink(run, pen.ink, theme), alpha),
        Ground::Code => code_ground_color(theme),
        Ground::Cover => color(theme.sunken),
    };
    Some(Pill {
        color: fill,
        radius: spec.radius,
        pad_x: spec.pad_x,
        pad_y: spec.pad_y,
        cover: spec.ground == Ground::Cover,
        edge: (spec.ground == Ground::Code)
            .then(|| code_edge_color(theme))
            .flatten(),
    })
}
