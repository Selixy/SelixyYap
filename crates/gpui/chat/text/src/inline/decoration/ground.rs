use gpui::Hsla;
use selixyyap_gpui_kit::{Theme, color};
use selixyyap_markdown::{Class, Ground, Run};

use crate::inline::{own_ink, tint};

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Pill {
    pub(crate) color: Hsla,
    pub(crate) radius: f32,
    pub(crate) pad_x: f32,
    pub(crate) pad_y: f32,
    pub(crate) cover: bool,
}

pub(crate) fn ground(run: &Run, ink: Hsla, theme: &Theme) -> Option<Pill> {
    let spec = Class::of(run).spec();
    let fill = match spec.ground {
        Ground::None => return None,
        Ground::Tint(alpha) => tint(own_ink(run, ink, theme), alpha),
        Ground::Panel => color(theme.panel),
        Ground::Cover => color(theme.sunken),
    };
    Some(Pill {
        color: fill,
        radius: spec.radius,
        pad_x: spec.pad_x,
        pad_y: spec.pad_y,
        cover: spec.ground == Ground::Cover,
    })
}
