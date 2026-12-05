pub(super) mod colour;
mod custom;

use super::model::Gradient;
use super::presets::{Preset, VICE_CITY, preset};
use crate::backdrop;
use crate::theme::Colour;
use colour::{from_hsl, hsl, luminance};
use custom::custom_gradient;
use selixyyap_discord::client_theme::ClientTheme;

const PRESET_BASE_AMOUNT: f32 = 0.5;
const PRESET_TEXT_AMOUNT: f32 = 0.38;

const VICE_CITY_OPACITY: f32 = 0.8;
const CUSTOM_DARK_TEXT_AMOUNT: f32 = 0.3;
const CUSTOM_LIGHT_TEXT_AMOUNT: f32 = 0.4;
const CUSTOM_BORDER_AMOUNT: f32 = 0.05;

pub fn of(theme: &ClientTheme) -> Option<Gradient> {
    of_scheme(theme, true)
}

pub fn of_scheme(theme: &ClientTheme, dark: bool) -> Option<Gradient> {
    match theme {
        ClientTheme::Preset(id) => preset(*id).map(|found| preset_gradient(found, dark)),
        ClientTheme::Custom(custom) => custom_gradient(custom, dark),
    }
}

fn preset_gradient(preset: &Preset, dark: bool) -> Gradient {
    let first = preset.stops.first().map_or(Colour::rgb(0), |stop| stop.0);
    let last = preset.stops.last().map_or(first, |stop| stop.0);
    let (base, text) = base_and_text(first, last, dark);
    let multiplier = if preset.id == VICE_CITY {
        VICE_CITY_OPACITY
    } else {
        1.0
    };
    Gradient {
        angle: preset.angle,
        stops: preset.stops.to_vec(),
        dark: preset.dark,
        base,
        base_amount: PRESET_BASE_AMOUNT,
        text,
        text_amount: PRESET_TEXT_AMOUNT,
        border_amount: PRESET_BASE_AMOUNT,
        overlay: overlay_colour(dark),
        overlays: backdrop::preset_overlays(dark, multiplier),
    }
}

fn overlay_colour(dark: bool) -> Colour {
    if dark {
        Colour::rgb(0x000000)
    } else {
        Colour::rgb(0xffffff)
    }
}

fn base_and_text(primary: Colour, secondary: Colour, dark: bool) -> (Colour, Colour) {
    let (mut darker, lighter) = if luminance(primary) > luminance(secondary) {
        (secondary, primary)
    } else {
        (primary, secondary)
    };
    let (hue, _, _) = hsl(darker);
    if hue == 0.0 {
        darker = lighter;
    }
    let (darker_hue, _, _) = hsl(darker);
    let (lighter_hue, _, _) = hsl(lighter);
    let text_hue = if dark { lighter_hue } else { darker_hue };
    let text_lightness = match ((200.0..=300.0).contains(&text_hue), dark) {
        (true, true) => 0.8,
        (true, false) => 0.25,
        (false, true) => 0.95,
        (false, false) => 0.15,
    };
    let base = if dark {
        from_hsl(darker_hue, 1.0, 0.05)
    } else {
        from_hsl(lighter_hue, 1.0, 0.9)
    };
    (base, from_hsl(text_hue, 1.0, text_lightness))
}
