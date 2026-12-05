mod text;
mod wash;

use gpui::{Hsla, Rgba};
use selixyyap_theme::{
    backdrop::{self, CONTROL_HOVER_WASH},
    theme::Colour,
};

pub use text::*;
pub use wash::*;

pub fn color(colour: Colour) -> Hsla {
    let channel = |value: u8| f32::from(value) / 255.0;
    Rgba {
        r: channel(colour.red()),
        g: channel(colour.green()),
        b: channel(colour.blue()),
        a: channel(colour.alpha()),
    }
    .into()
}

pub fn rgb_color(rgb: u32) -> Hsla {
    color(Colour::rgb(rgb))
}

pub fn card_block_color() -> Hsla {
    color(
        backdrop::Rgba {
            a: CONTROL_HOVER_WASH,
            ..backdrop::WASH
        }
        .into(),
    )
}
