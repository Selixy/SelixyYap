use super::{Rgba, oklab_mix};

pub const INPUT_OPACITY_DARK: f32 = 0.1216;
pub const INPUT_OPACITY_LIGHT: f32 = 0.0196;
pub const BORDER_WASH: f32 = 0.1216;
pub const NORMAL_BORDER_WASH: f32 = 0.2;
pub const STRONG_BORDER_WASH: f32 = 0.4392;
pub const ROW_HOVER_WASH: f32 = 0.1216;
pub const HOVER_WASH: f32 = 0.1216;
pub const ACTIVE_WASH: f32 = 0.2;
pub const CONTROL_WASH: f32 = 0.1216;
pub const CONTROL_HOVER_WASH: f32 = 0.1608;
pub const CONTROL_ACTIVE_WASH: f32 = 0.2;
pub const MUTED_WASH: f32 = 0.0784;
pub const BLACK: Rgba = Rgba {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 1.0,
};
pub const WASH: Rgba = Rgba {
    r: 0.592_153_6,
    g: 0.592_153_6,
    b: 0.623_526_4,
    a: 1.0,
};

pub fn solid(stops: &[Rgba], overlay: Rgba, opacity: f32) -> Rgba {
    let count = stops.len().max(1) as f32;
    let sum = stops
        .iter()
        .fold([0.0f32; 3], |sum, stop| [sum[0] + stop.r, sum[1] + stop.g, sum[2] + stop.b]);
    let keep = 1.0 - opacity;
    Rgba {
        r: sum[0] / count * keep + overlay.r * opacity,
        g: sum[1] / count * keep + overlay.g * opacity,
        b: sum[2] / count * keep + overlay.b * opacity,
        a: 1.0,
    }
}

pub fn laid(colour: Rgba, overlay: Rgba, opacity: f32) -> Rgba {
    Rgba {
        r: colour.r * (1.0 - opacity) + overlay.r * opacity,
        g: colour.g * (1.0 - opacity) + overlay.g * opacity,
        b: colour.b * (1.0 - opacity) + overlay.b * opacity,
        a: 1.0,
    }
}

pub fn input_opacity(dark: bool) -> f32 {
    if dark {
        INPUT_OPACITY_DARK
    } else {
        INPUT_OPACITY_LIGHT
    }
}

pub fn wash(colour: Rgba, alpha: f32, base: Rgba, amount: f32) -> Rgba {
    let tinted = oklab_mix(Rgba { a: alpha, ..colour }, Rgba { a: alpha, ..base }, amount);
    Rgba { a: alpha, ..tinted }
}
