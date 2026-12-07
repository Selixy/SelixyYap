use std::time::{Duration, Instant};

const DURATION: Duration = Duration::from_millis(150);
const EASE_OUT_X: f32 = 0.58;
const HALVINGS: u32 = 16;

#[derive(Clone, Copy, Debug)]
pub struct Fade {
    pub target: f32,
    from: f32,
    start: Instant,
}

fn ease_out(progress: f32) -> f32 {
    let curve = |step: f32, second: f32| {
        let rest = 1.0 - step;
        3.0 * rest * step * step * second + step * step * step
    };
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..HALVINGS {
        let middle = (low + high) / 2.0;
        if curve(middle, EASE_OUT_X) < progress {
            low = middle;
        } else {
            high = middle;
        }
    }
    curve(low, 1.0)
}

impl Fade {
    pub fn new(value: f32, now: Instant) -> Self {
        Self {
            target: value,
            from: value,
            start: now,
        }
    }

    pub fn aim(&mut self, target: f32, now: Instant, delay: Duration) {
        if target != self.target {
            self.from = self.value(now);
            self.target = target;
            self.start = now + delay;
        }
    }

    pub fn value(&self, now: Instant) -> f32 {
        if self.settled(now) {
            return self.target;
        }
        let spent = now.saturating_duration_since(self.start).as_secs_f32();
        let eased = ease_out(spent / DURATION.as_secs_f32());
        self.from + (self.target - self.from) * eased
    }

    pub fn settled(&self, now: Instant) -> bool {
        self.from == self.target || now.saturating_duration_since(self.start) >= DURATION
    }
}
