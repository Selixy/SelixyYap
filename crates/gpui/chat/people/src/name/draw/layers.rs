use gpui::{Hsla, white};

use crate::name::motion::{neon_front, pop_face, pop_shadow, toon_front};

const NEON: u8 = 3;
const TOON: u8 = 4;
const POP: u8 = 5;
const HALO_RATIO: f32 = 0.12;
const HALO_ALPHA: f32 = 0.28;
const NEON_EDGE: f32 = 1.0;
const STROKE: f32 = 1.5;
const TOON_SHADE: f32 = 0.4;
const POP_SHADE: f32 = 0.2;
const AROUND: [(f32, f32); 8] = [
    (-1.0, 0.0),
    (1.0, 0.0),
    (0.0, -1.0),
    (0.0, 1.0),
    (-0.7, -0.7),
    (0.7, -0.7),
    (-0.7, 0.7),
    (0.7, 0.7),
];

#[derive(Clone, Copy)]
pub(super) struct Layer {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) fill: Hsla,
}

fn ring(radius: f32, drop: f32, fill: Hsla) -> impl Iterator<Item = Layer> {
    AROUND.into_iter().map(move |(x, y)| Layer {
        x: x * radius,
        y: y * radius + drop,
        fill,
    })
}

fn shade(fill: Hsla, factor: f32) -> Hsla {
    Hsla {
        l: fill.l * factor,
        ..fill
    }
}

pub(super) fn layers(effect: u8, main: Hsla, size: f32, time: f32) -> Vec<Layer> {
    match effect {
        NEON => ring(size * HALO_RATIO, 0.0, main.opacity(HALO_ALPHA))
            .chain(ring(NEON_EDGE, 0.0, main))
            .collect(),
        TOON => ring(STROKE, 0.0, shade(main, TOON_SHADE)).collect(),
        POP => {
            let dark = shade(main, POP_SHADE);
            let drop = size * pop_shadow(time) + STROKE;
            let lift = size * pop_face(time);
            ring(STROKE, drop, dark)
                .chain([Layer {
                    x: 0.0,
                    y: drop,
                    fill: main,
                }])
                .chain(ring(STROKE, lift, dark))
                .collect()
        }
        _ => Vec::new(),
    }
}

pub(super) fn front(effect: u8, main: Hsla, time: f32) -> Hsla {
    match effect {
        NEON => neon_front(main, time),
        TOON => toon_front(main, time),
        POP => white(),
        _ => main,
    }
}

pub(super) fn lift(effect: u8, size: f32, time: f32) -> f32 {
    match effect {
        POP => size * pop_face(time),
        _ => 0.0,
    }
}
