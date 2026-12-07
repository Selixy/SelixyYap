mod chosen;
mod face;
mod level;
mod paint;

use gpui::App;
use selixyyap_theme::{
    backdrop::{laid, neutral, oklab_mix},
    standard_theme::STANDARD,
    theme::{Colour, Theme},
};

pub use chosen::{Chosen, input_ground, plain_theme, pressed_wash};
pub use face::{bottom_fade, framed_ground, gradient_layers, ground, rounded_ground};
pub use level::Level;
pub use paint::Paint;

use crate::theme::{backdrop_gradient, standard_dark, theme};

const STRONG_TEXT_LIFT: f32 = 0.75;
const CHANNELS_DEFAULT_DARK: u32 = 0x81828a;

pub fn base_theme(cx: &App) -> Theme {
    cx.try_global::<Chosen>()
        .map_or_else(|| theme(cx), |chosen| chosen.base)
}

pub fn strong_text(cx: &App) -> Colour {
    let base = base_theme(cx);
    let strong = laid(base.text.into(), base.overlay.into(), STRONG_TEXT_LIFT);
    backdrop_gradient(cx).map_or(strong.into(), |gradient| {
        oklab_mix(strong, gradient.text.into(), gradient.text_amount).into()
    })
}

pub fn channel_text(cx: &App) -> Colour {
    let base = base_theme(cx);
    let ink = if base.bonfire() {
        Colour::rgb(CHANNELS_DEFAULT_DARK)
    } else {
        base.muted
    };
    backdrop_gradient(cx).map_or(ink, |gradient| {
        oklab_mix(ink.into(), gradient.text.into(), gradient.text_amount).into()
    })
}

pub fn sheet_ground(cx: &App) -> Colour {
    backdrop_gradient(cx).map_or(theme(cx).panel, |gradient| {
        let darker = standard_dark().panel;
        oklab_mix(darker.into(), gradient.base.into(), gradient.base_amount).into()
    })
}

pub fn viewer_theme(cx: &App) -> Theme {
    let onyx = STANDARD[2].theme;
    backdrop_gradient(cx).map_or(onyx, |gradient| neutral(onyx, gradient))
}
