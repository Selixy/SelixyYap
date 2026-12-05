use crate::theme::Colour;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl From<Colour> for Rgba {
    fn from(colour: Colour) -> Self {
        let channel = |value: u8| f32::from(value) / 255.0;
        Self {
            r: channel(colour.red()),
            g: channel(colour.green()),
            b: channel(colour.blue()),
            a: channel(colour.alpha()),
        }
    }
}

impl From<Rgba> for Colour {
    fn from(rgba: Rgba) -> Self {
        let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u32;
        Colour::rgba(
            (channel(rgba.r) << 24)
                | (channel(rgba.g) << 16)
                | (channel(rgba.b) << 8)
                | channel(rgba.a),
        )
    }
}
