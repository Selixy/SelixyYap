use super::colour::{from_hsl, hsl, luminance};
use super::{
    CUSTOM_BORDER_AMOUNT, CUSTOM_DARK_TEXT_AMOUNT, CUSTOM_LIGHT_TEXT_AMOUNT, overlay_colour,
};
use crate::backdrop;
use crate::gradient::model::Gradient;
use crate::theme::{Colour, parse};
use selixyyap_discord::client_theme::CustomTheme;

pub(super) fn custom_gradient(custom: &CustomTheme, dark: bool) -> Option<Gradient> {
    let colours: Vec<Colour> = custom
        .colours
        .iter()
        .filter_map(|text| parse(text))
        .collect();
    if colours.is_empty() {
        return None;
    }
    let last = (colours.len() - 1).max(1) as f32;
    let darkest = colours
        .iter()
        .copied()
        .min_by(|a, b| luminance(*a).total_cmp(&luminance(*b)))?;
    let lightest = colours
        .iter()
        .copied()
        .max_by(|a, b| luminance(*a).total_cmp(&luminance(*b)))?;
    let stops = colours
        .into_iter()
        .enumerate()
        .map(|(index, colour)| {
            let at = custom
                .stops
                .get(index)
                .map_or(index as f32 / last, |stop| stop / 100.0);
            (colour, at.clamp(0.0, 1.0))
        })
        .collect();
    let mix_base = custom.base_mix.clamp(0, 100) as f32;
    let left = 100.0 - mix_base;
    let mix = (30.0 + 0.7 * left) / 100.0;
    let (picked, lightness) = if dark {
        (darkest, (100.0 - 0.1 * left) / 100.0)
    } else {
        (lightest, 0.05 * left / 100.0)
    };
    let (hue, saturation, _) = hsl(picked);
    let (base, base_amount, text_amount) = if dark {
        (
            from_hsl(hue, 1.0, 0.05),
            (60.0 + 0.4 * left) / 100.0,
            CUSTOM_DARK_TEXT_AMOUNT,
        )
    } else {
        (
            from_hsl(hue, 1.0, 0.9),
            (30.0 - 0.2 * mix_base) / 100.0,
            CUSTOM_LIGHT_TEXT_AMOUNT,
        )
    };
    Some(Gradient {
        angle: custom.angle as f32,
        stops,
        dark,
        base,
        base_amount,
        text: from_hsl(hue, saturation, lightness),
        text_amount,
        border_amount: CUSTOM_BORDER_AMOUNT,
        overlay: overlay_colour(dark),
        overlays: backdrop::custom_overlays(dark, mix),
    })
}
