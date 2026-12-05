use crate::theme::Colour;

pub(in crate::gradient) fn luminance(colour: Colour) -> f32 {
    let linear = |channel: u8| {
        let value = f32::from(channel) / 255.0;
        if value <= 0.03928 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(colour.red()) + 0.7152 * linear(colour.green()) + 0.0722 * linear(colour.blue())
}

pub(in crate::gradient) fn hsl(colour: Colour) -> (f32, f32, f32) {
    let [r, g, b] = [colour.red(), colour.green(), colour.blue()].map(|c| f32::from(c) / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let lightness = (max + min) / 2.0;
    let delta = max - min;
    if delta == 0.0 {
        return (0.0, 0.0, lightness);
    }
    let saturation = delta / (1.0 - (2.0 * lightness - 1.0).abs());
    let hue = if max == r {
        60.0 * ((g - b) / delta).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    (hue, saturation, lightness)
}

pub(in crate::gradient) fn from_hsl(hue: f32, saturation: f32, lightness: f32) -> Colour {
    let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
    let side = chroma * (1.0 - ((hue / 60.0).rem_euclid(2.0) - 1.0).abs());
    let (r, g, b) = match (hue.rem_euclid(360.0) / 60.0) as u32 {
        0 => (chroma, side, 0.0),
        1 => (side, chroma, 0.0),
        2 => (0.0, chroma, side),
        3 => (0.0, side, chroma),
        4 => (side, 0.0, chroma),
        _ => (chroma, 0.0, side),
    };
    let offset = lightness - chroma / 2.0;
    let byte = |value: f32| (((value + offset) * 255.0).round().clamp(0.0, 255.0)) as u32;
    Colour::rgb((byte(r) << 16) | (byte(g) << 8) | byte(b))
}
