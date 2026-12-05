mod campaign;
mod first;
mod second;

pub use campaign::{Campaign, VICE_CITY, vice_city};

use crate::theme::Colour;

pub struct Preset {
    pub id: u32,
    pub name: &'static str,
    pub angle: f32,
    pub dark: bool,
    pub stops: &'static [(Colour, f32)],
}

const LISTED: [u32; 22] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17, 18, 20, 21, 19, 22,
];

pub fn listed() -> impl Iterator<Item = &'static Preset> {
    LISTED.iter().filter_map(|id| preset(*id))
}

pub fn preset(id: u32) -> Option<&'static Preset> {
    first::PRESETS
        .iter()
        .chain(second::PRESETS)
        .find(|preset| preset.id == id)
}
