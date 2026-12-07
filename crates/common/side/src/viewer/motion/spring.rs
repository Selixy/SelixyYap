use std::time::Instant;

const TENSION: f32 = 300.0;
const FRICTION: f32 = 30.0;

#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub target: f32,
    from: f32,
    velocity: f32,
    start: Instant,
    precision: f32,
}

impl Spring {
    pub fn new(value: f32, precision: f32, now: Instant) -> Self {
        Self {
            target: value,
            from: value,
            velocity: 0.0,
            start: now,
            precision,
        }
    }

    pub fn jump(&mut self, value: f32) {
        self.target = value;
        self.from = value;
        self.velocity = 0.0;
    }

    pub fn aim(&mut self, target: f32, now: Instant) {
        let (value, velocity) = self.at(now);
        self.from = value;
        self.velocity = velocity;
        self.target = target;
        self.start = now;
    }

    pub fn at(&self, now: Instant) -> (f32, f32) {
        let time = now.saturating_duration_since(self.start).as_secs_f32();
        let decay = FRICTION / 2.0;
        let pulse = (TENSION - decay * decay).sqrt();
        let first = self.from - self.target;
        let second = (self.velocity + decay * first) / pulse;
        let envelope = (-decay * time).exp();
        let (sine, cosine) = (pulse * time).sin_cos();
        let away = envelope * (first * cosine + second * sine);
        let turn = envelope * pulse * (second * cosine - first * sine);
        let velocity = turn - decay * away;
        if away.abs() < self.precision && velocity.abs() < self.precision * decay {
            (self.target, 0.0)
        } else {
            (self.target + away, velocity)
        }
    }

    pub fn settled(&self, now: Instant) -> bool {
        self.at(now) == (self.target, 0.0)
    }
}
