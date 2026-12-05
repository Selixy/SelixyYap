#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub(super) fn whole(x: f32, y: f32, width: f32, height: f32) -> Self {
        let (left, top) = (x.round(), y.round());
        Self {
            x: left,
            y: top,
            width: (x + width).round() - left,
            height: (y + height).round() - top,
        }
    }
}
