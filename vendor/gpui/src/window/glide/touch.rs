//! Touchpad gesture: the finger's deltas pass straight through, only the coast after release is added.
//! The release speed is the displacement of the last 100 ms, so a burst of events never inflates it.
//! See README.selixyyap.md.

use crate::{Pixels, Point, point, px};
use std::time::{Duration, Instant};

const WINDOW: f32 = 0.1;
const COAST_FRICTION: f32 = 0.32;
const COAST_MIN_SPEED: f32 = 30.0;
const COAST_MAX_SPEED: f32 = 6000.0;
const FLICK_MAX_AGE: Duration = Duration::from_millis(80);

#[derive(Default)]
pub(super) struct Touch {
    recent: Point<f32>,
    sample: Option<Instant>,
    coast: Point<f32>,
}

impl Touch {
    pub(super) fn cancel(&mut self) {
        self.recent = Point::default();
        self.sample = None;
        self.coast = Point::default();
    }

    pub(super) fn active(&self) -> bool {
        self.coast != Point::default()
    }

    pub(super) fn track(&mut self, delta: Point<Pixels>, now: Instant) {
        self.coast = Point::default();
        let elapsed = self.sample.map(|at| now.duration_since(at));
        let decay = match elapsed {
            Some(elapsed) if elapsed < FLICK_MAX_AGE => (-elapsed.as_secs_f32() / WINDOW).exp(),
            _ => 0.0,
        };
        self.recent = point(
            self.recent.x * decay + f32::from(delta.x),
            self.recent.y * decay + f32::from(delta.y),
        );
        self.sample = Some(now);
    }

    pub(super) fn release(&mut self, delta: Point<Pixels>, now: Instant) {
        let fresh = self
            .sample
            .is_some_and(|at| now.duration_since(at) < FLICK_MAX_AGE);
        if fresh {
            self.track(delta, now);
            let speed = |recent: f32| (recent / WINDOW).clamp(-COAST_MAX_SPEED, COAST_MAX_SPEED);
            self.coast = point(speed(self.recent.x), speed(self.recent.y));
        }
        self.recent = Point::default();
        self.sample = None;
        if self.coast.x.abs() < COAST_MIN_SPEED && self.coast.y.abs() < COAST_MIN_SPEED {
            self.coast = Point::default();
        }
    }

    pub(super) fn advance(&mut self, dt: f32) -> Point<Pixels> {
        let drag = (-dt / COAST_FRICTION).exp();
        let reach = COAST_FRICTION * (1.0 - drag);
        let moved = point(px(self.coast.x * reach), px(self.coast.y * reach));
        self.coast = point(self.coast.x * drag, self.coast.y * drag);
        if self.coast.x.abs() < COAST_MIN_SPEED && self.coast.y.abs() < COAST_MIN_SPEED {
            self.coast = Point::default();
        }
        moved
    }
}
