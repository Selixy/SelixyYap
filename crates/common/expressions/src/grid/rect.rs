#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Scroll {
    pub top: f32,
    pub height: f32,
}

impl Default for Scroll {
    fn default() -> Self {
        Self {
            top: 0.0,
            height: 300.0,
        }
    }
}
