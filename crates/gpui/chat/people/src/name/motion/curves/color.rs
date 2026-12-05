use gpui::{Hsla, Rgba, white};

use super::timing::{FLICKER_CURVE, SWAY_CURVE};
use crate::name::motion::keys::keys;

const FLICKER: [(f32, f32); 11] = [
    (0.0, 0.0),
    (0.15, 0.0),
    (0.16, 1.0),
    (0.18, 0.0),
    (0.20, 0.0),
    (0.22, 1.0),
    (0.23, 0.0),
    (0.25, 0.0),
    (0.28, 1.0),
    (0.50, 0.0),
    (1.0, 0.0),
];
const TOON_SWEEP: [(f32, f32); 4] = [(0.0, 0.0), (0.05, 0.0), (0.55, 1.0), (1.0, 1.0)];
const TOON_BANDS: f32 = 0.75;
const TOON_HALF_WINDOW: f32 = 0.125;

fn mix(from: Hsla, to: Hsla, at: f32) -> Hsla {
    let (from, to) = (Rgba::from(from), Rgba::from(to));
    let blend = |from: f32, to: f32| from + (to - from) * at;
    Rgba {
        r: blend(from.r, to.r),
        g: blend(from.g, to.g),
        b: blend(from.b, to.b),
        a: 1.0,
    }
    .into()
}

fn lit(fill: Hsla, factor: f32) -> Hsla {
    Hsla {
        l: (fill.l * factor).min(1.0),
        ..fill
    }
}

pub(crate) fn neon_front(main: Hsla, time: f32) -> Hsla {
    let tint = Hsla {
        s: (main.s * 1.1 + 0.1).min(1.0),
        l: 0.85,
        ..main
    };
    mix(white(), tint, keys(&FLICKER, FLICKER_CURVE, time))
}

pub(crate) fn toon_front(main: Hsla, time: f32) -> Hsla {
    let (light1, light2) = (lit(main, 1.2), lit(main, 1.6));
    let bands = [
        (0.0, white()),
        (0.08, light2),
        (0.15, light1),
        (0.25, main),
        (0.45, light2),
        (0.55, main),
        (0.75, white()),
        (0.83, light2),
        (0.9, light1),
        (1.0, main),
    ];
    let sweep = keys(&TOON_SWEEP, SWAY_CURVE, time);
    let at = sweep * TOON_BANDS + TOON_HALF_WINDOW;
    let after = bands
        .iter()
        .position(|(stop, _)| *stop >= at)
        .unwrap_or(9)
        .max(1);
    let ((from_at, from), (to_at, to)) = (bands[after - 1], bands[after]);
    mix(from, to, (at - from_at) / (to_at - from_at))
}
