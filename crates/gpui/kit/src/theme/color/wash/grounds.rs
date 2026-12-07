use gpui::{App, Hsla};
use selixyyap_theme::backdrop::{ACTIVE_WASH, CONTROL_HOVER_WASH, HOVER_WASH, Rgba, WASH, wash};

use crate::{backdrop_gradient, color, rgb_color, theme, wash_color};

const NAV_ACTIVE_WASH: f32 = 0.1608;
const SPOILER_DARK: [u32; 2] = [0x7d7e87, 0x9d9ea5];
const SPOILER_LIGHT: [u32; 2] = [0x8f9097, 0x70717a];

pub fn border_wash_color(alpha: f32, cx: &App) -> Hsla {
    let edge = backdrop_gradient(cx).map_or(Rgba { a: alpha, ..WASH }, |gradient| {
        wash(WASH, alpha, gradient.base.into(), gradient.border_amount)
    });
    color(edge.into())
}

pub fn embed_ground_color(cx: &App) -> Hsla {
    if backdrop_gradient(cx).is_some() {
        wash_color(HOVER_WASH)
    } else {
        color(theme(cx).raised)
    }
}

pub fn nav_active_color(cx: &App) -> Hsla {
    if backdrop_gradient(cx).is_some() {
        color(
            Rgba {
                a: NAV_ACTIVE_WASH,
                ..WASH
            }
            .into(),
        )
    } else {
        color(theme(cx).active)
    }
}

pub fn spoiler_color(hovered: bool, cx: &App) -> Hsla {
    let theme = theme(cx);
    let [rest, hover] = if theme.dark {
        SPOILER_DARK
    } else {
        SPOILER_LIGHT
    };
    let neutral = rgb_color(if hovered { hover } else { rest });
    let Some(gradient) = backdrop_gradient(cx) else {
        return neutral;
    };
    let neutral = gpui::Rgba::from(neutral);
    let neutral = Rgba {
        r: neutral.r,
        g: neutral.g,
        b: neutral.b,
        a: 1.0,
    };
    color(wash(neutral, 1.0, gradient.base.into(), gradient.base_amount).into())
}

pub fn icon_hover_colors() -> [Hsla; 2] {
    [wash_color(ACTIVE_WASH), wash_color(CONTROL_HOVER_WASH)]
}
