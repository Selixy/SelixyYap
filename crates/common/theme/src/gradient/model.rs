use crate::theme::Colour;

#[derive(Clone, Debug, PartialEq)]
pub struct Gradient {
    pub angle: f32,
    pub stops: Vec<(Colour, f32)>,
    pub dark: bool,
    pub base: Colour,
    pub base_amount: f32,
    pub text: Colour,
    pub text_amount: f32,
    pub border_amount: f32,
    pub overlay: Colour,
    pub overlays: Overlays,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Overlays {
    pub lowest: f32,
    pub lower: f32,
    pub low: f32,
    pub chat: f32,
    pub high: f32,
    pub higher: f32,
    pub highest: f32,
}
