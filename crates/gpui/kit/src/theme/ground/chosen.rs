use gpui::{App, Corners, Div, Global, Hsla, Pixels};
use selixyyap_theme::{
    backdrop::{self, BLACK, CONTROL_ACTIVE_WASH, Rgba, WASH, input_opacity, laid},
    gradient::Gradient,
    theme::Theme,
};

use super::{Level, Paint, framed_ground};
use crate::theme::{color, theme};

pub type Grounds = [std::sync::Arc<Paint>; Level::COUNT];

pub struct Chosen {
    pub base: Theme,
    pub gradient: Option<Gradient>,
    pub shown: Theme,
    pub plain: Theme,
    grounds: Option<Grounds>,
}

impl Chosen {
    pub fn new(base: Theme, gradient: Option<Gradient>) -> Self {
        let shown = gradient
            .as_ref()
            .map_or(base, |gradient| backdrop::over(base, gradient));
        let plain = gradient
            .as_ref()
            .map_or(base, |gradient| backdrop::neutral(base, gradient));
        let grounds = gradient
            .as_ref()
            .map(|gradient| Level::ALL.map(|level| Paint::new(gradient, level)));
        Self {
            base,
            gradient,
            shown,
            plain,
            grounds,
        }
    }

    pub fn grounds(cx: &App) -> Option<&Grounds> {
        cx.try_global::<Self>()
            .and_then(|chosen| chosen.grounds.as_ref())
    }
}

impl Global for Chosen {}

pub fn plain_theme(cx: &App) -> Theme {
    cx.try_global::<Chosen>()
        .map_or_else(|| crate::theme::theme(cx), |chosen| chosen.plain)
}

pub fn input_ground(cx: &App, corners: Corners<Pixels>) -> Div {
    let theme = theme(cx);
    let plain = laid(theme.chat.into(), BLACK, input_opacity(theme.dark));
    framed_ground(cx, Level::Low, plain.into(), corners, [1.0; 4])
}

pub fn pressed_wash() -> Hsla {
    let wash = Rgba {
        a: CONTROL_ACTIVE_WASH,
        ..WASH
    };
    color(wash.into())
}
