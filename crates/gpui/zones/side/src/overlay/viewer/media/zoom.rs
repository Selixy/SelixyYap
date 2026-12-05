use gpui::{Pixels, Point, px};
use selixyyap_core::zoom::Step;

const FACTOR: f32 = 1.25;
const MOST: i32 = 6;
const CLICKED: i32 = 3;
const SLACK: f32 = 4.0;

#[derive(Default)]
pub struct Zoom {
    level: i32,
    pub offset: Point<Pixels>,
    grab: Option<Point<Pixels>>,
    moved: bool,
}

impl Zoom {
    pub fn step(&mut self, step: Step) {
        self.level = match step {
            Step::In => (self.level + 1).min(MOST),
            Step::Out => (self.level - 1).max(0),
            Step::Reset => 0,
        };
        if self.level == 0 {
            self.offset = Point::default();
        }
    }

    pub fn scale(&self) -> f32 {
        FACTOR.powi(self.level)
    }

    pub fn press(&mut self, position: Point<Pixels>) {
        self.grab = Some(position);
        self.moved = false;
    }

    pub fn drag(&mut self, position: Point<Pixels>) -> bool {
        let Some(grab) = self.grab else {
            return false;
        };
        let by = position - grab;
        self.moved |= by.x.abs() > px(SLACK) || by.y.abs() > px(SLACK);
        if !self.moved || self.level == 0 {
            return false;
        }
        self.offset = self.offset + by;
        self.grab = Some(position);
        true
    }

    pub fn release(&mut self) -> bool {
        if self.grab.take().is_none() || self.moved {
            return false;
        }
        if self.level == 0 {
            self.level = CLICKED;
        } else {
            self.step(Step::Reset);
        }
        true
    }
}
