mod chosen;
mod face;
mod level;
mod paint;

use gpui::App;
use selixyyap_theme::{
    backdrop::{laid, oklab_mix},
    theme::{Colour, Theme},
};

pub use face::{bottom_fade, framed_ground, gradient_layers, ground, rounded_ground};
pub use level::Level;
pub use paint::Paint;
pub use chosen::{Chosen, input_ground, plain_theme, pressed_wash};

use crate::theme::{backdrop_gradient, standard_dark, theme};

const STRONG_TEXT_LIFT: f32 = 0.75;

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

pub fn sheet_ground(cx: &App) -> Colour {
    backdrop_gradient(cx).map_or(theme(cx).panel, |gradient| {
        let darker = standard_dark().panel;
        oklab_mix(darker.into(), gradient.base.into(), gradient.base_amount).into()
    })
}
