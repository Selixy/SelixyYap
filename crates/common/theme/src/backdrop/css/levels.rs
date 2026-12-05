use crate::gradient::Overlays;

const PRESET_DARK: [f32; 7] = [0.9, 0.85, 0.8, 0.8, 0.75, 0.7, 0.65];
const PRESET_LIGHT: [f32; 7] = [0.85, 0.8, 0.75, 0.85, 0.7, 0.65, 0.95];
const CUSTOM_DARK_BASE: [f32; 7] = [0.54, 0.51, 0.48, 0.48, 0.45, 0.42, 0.39];
const CUSTOM_DARK_WEIGHT: [f32; 7] = [0.9, 0.85, 0.8, 0.8, 0.75, 0.7, 0.65];
const CUSTOM_LIGHT_BASE: [f32; 5] = [0.51, 0.48, 0.45, 0.42, 0.325];
const CUSTOM_LIGHT_WEIGHT: [f32; 5] = [0.85, 0.8, 0.75, 0.7, 0.65];
const CUSTOM_MIX_SHARE: f32 = 0.4;
const CUSTOM_HIGHER_MIX_SHARE: f32 = 0.5;
const CUSTOM_CHAT_LIGHT: f32 = 0.95;
const CUSTOM_HIGHEST_LIGHT: f32 = 1.0;

fn overlays(levels: [f32; 7]) -> Overlays {
    let [lowest, lower, low, chat, high, higher, highest] =
        levels.map(|level| level.clamp(0.0, 1.0));
    Overlays {
        lowest,
        lower,
        low,
        chat,
        high,
        higher,
        highest,
    }
}

pub fn preset_overlays(dark: bool, multiplier: f32) -> Overlays {
    let levels = if dark { PRESET_DARK } else { PRESET_LIGHT };
    overlays(levels.map(|level| level * multiplier))
}

pub fn custom_overlays(dark: bool, mix: f32) -> Overlays {
    if dark {
        let mut levels = [0.0; 7];
        for (level, (base, weight)) in levels
            .iter_mut()
            .zip(CUSTOM_DARK_BASE.iter().zip(CUSTOM_DARK_WEIGHT))
        {
            *level = base + mix * CUSTOM_MIX_SHARE * weight;
        }
        return overlays(levels);
    }
    let step = |index: usize, share: f32| {
        CUSTOM_LIGHT_BASE[index] + mix * share * CUSTOM_LIGHT_WEIGHT[index]
    };
    overlays([
        step(0, CUSTOM_MIX_SHARE),
        step(1, CUSTOM_MIX_SHARE),
        step(2, CUSTOM_MIX_SHARE),
        CUSTOM_CHAT_LIGHT * (0.6 + mix * CUSTOM_MIX_SHARE),
        step(3, CUSTOM_MIX_SHARE),
        step(4, CUSTOM_HIGHER_MIX_SHARE),
        CUSTOM_HIGHEST_LIGHT * (0.8 + mix * 0.2),
    ])
}
