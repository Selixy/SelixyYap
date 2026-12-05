use gpui::{FontWeight, Hsla};
use selixyyap_gpui_kit::Theme;
use selixyyap_markdown::{Class, Run};

use crate::Tone;

pub(crate) fn own_ink(run: &Run, fallback: Hsla, theme: &Theme) -> Hsla {
    run.color.map_or(fallback, |rgb| Tone::resolve(rgb, theme))
}

pub(crate) fn tint(ink: Hsla, alpha: f32) -> Hsla {
    Hsla { a: alpha, ..ink }
}

pub(crate) fn mention_weight(class: Class, weight: FontWeight) -> FontWeight {
    match class {
        Class::Mention if weight.0 < FontWeight::MEDIUM.0 => FontWeight::MEDIUM,
        _ => weight,
    }
}
