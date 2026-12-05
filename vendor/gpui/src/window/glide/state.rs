//! What is left to scroll: the spring for wheel notches, the coast for touchpad flicks.
//! Pure state, stepped once per frame by the window.
//! See README.selixyyap.md.

use super::{spring::spring, touch::Touch};
use crate::{Modifiers, Pixels, Point, point};
use std::time::Instant;

const SETTLED_LINES: f32 = 0.004;
const SETTLED_SPEED: f32 = 0.05;

pub(crate) struct Glide {
    pub(super) lines: Point<f32>,
    pub(super) speed: Point<f32>,
    pub(super) touch: Touch,
    pub(super) last_tick: Instant,
    pub(super) running: bool,
    pub(super) replay: bool,
    pub(super) modifiers: Modifiers,
}

impl Default for Glide {
    fn default() -> Self {
        Self {
            lines: Point::default(),
            speed: Point::default(),
            touch: Touch::default(),
            last_tick: Instant::now(),
            running: false,
            replay: false,
            modifiers: Modifiers::default(),
        }
    }
}

impl Glide {
    pub(super) fn stop(&mut self) {
        self.lines = Point::default();
        self.speed = Point::default();
        self.touch.cancel();
    }

    pub(super) fn active(&self) -> bool {
        self.lines != Point::default() || self.touch.active()
    }

    pub(super) fn step(&mut self, dt: f32) -> (Point<f32>, Point<Pixels>) {
        let (x, vx) = spring(self.lines.x, self.speed.x, dt);
        let (y, vy) = spring(self.lines.y, self.speed.y, dt);
        let mut moved = point(self.lines.x - x, self.lines.y - y);
        self.lines = point(x, y);
        self.speed = point(vx, vy);
        let near = x.abs() < SETTLED_LINES && y.abs() < SETTLED_LINES;
        if near && vx.abs() < SETTLED_SPEED && vy.abs() < SETTLED_SPEED {
            moved = point(moved.x + x, moved.y + y);
            self.lines = Point::default();
            self.speed = Point::default();
        }
        (moved, self.touch.advance(dt))
    }
}
