use super::timing::SWAY_CURVE;
use crate::name::motion::keys::keys;

const GUMMY_DELAY: f32 = 0.0125;
const POP_FACE: [(f32, f32); 5] = [
    (0.0, 0.0),
    (0.18, -0.05),
    (0.35, 0.08),
    (0.5, 0.0),
    (1.0, 0.0),
];
const POP_SHADOW: [(f32, f32); 5] = [
    (0.0, 0.08),
    (0.18, 0.13),
    (0.35, 0.0),
    (0.5, 0.08),
    (1.0, 0.08),
];
const SQUISH_X: [(f32, f32); 7] = [
    (0.0, 1.0),
    (0.07, 1.28),
    (0.14, 0.82),
    (0.21, 1.1),
    (0.28, 0.96),
    (0.35, 1.0),
    (1.0, 1.0),
];
const SQUISH_Y: [(f32, f32); 7] = [
    (0.0, 1.0),
    (0.07, 0.72),
    (0.14, 1.18),
    (0.21, 0.9),
    (0.28, 1.04),
    (0.35, 1.0),
    (1.0, 1.0),
];

pub(crate) fn pop_face(time: f32) -> f32 {
    keys(&POP_FACE, SWAY_CURVE, time)
}

pub(crate) fn pop_shadow(time: f32) -> f32 {
    keys(&POP_SHADOW, SWAY_CURVE, time)
}

pub(crate) fn prism_phase(time: f32) -> f32 {
    time
}

pub(crate) fn squish(time: f32, index: usize) -> (f32, f32) {
    let at = time - index as f32 * GUMMY_DELAY;
    (
        keys(&SQUISH_X, SWAY_CURVE, at),
        keys(&SQUISH_Y, SWAY_CURVE, at),
    )
}
