use std::time::Instant;

const STEP: f32 = 1.0 / 240.0;
const TENSION: f32 = 200.0;
const FRICTION: f32 = 35.0;
const MASS: f32 = 2.0;
const THRESHOLD: f32 = 0.001;
const MAX_LAG: f32 = 2.0;

#[derive(Default)]
pub(in crate::timeline) struct Spring {
    velocity: f32,
    lag: f32,
    last: Option<Instant>,
}

impl Spring {
    pub(super) fn advance(&mut self, rest: f32, now: Instant) -> Option<f32> {
        let Some(last) = self.last.replace(now) else {
            return Some(rest);
        };
        self.lag = (self.lag + (now - last).as_secs_f32()).min(MAX_LAG);
        let mut rest = rest;
        while self.lag > STEP {
            self.lag -= STEP;
            let accel = (-TENSION * rest - FRICTION * self.velocity) / MASS;
            self.velocity += accel * STEP;
            let next = rest + self.velocity * STEP;
            let crossed = next == 0.0 || next.signum() != rest.signum();
            if crossed || (accel * STEP).abs() < THRESHOLD {
                return None;
            }
            rest = next;
        }
        Some(rest)
    }
}
