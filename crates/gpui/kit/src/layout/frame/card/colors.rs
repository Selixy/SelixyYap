// Les couleurs d'une carte : celles de `--background-base-low`, `--background-surface-higher`,
// `--background-mod-muted` et `--border-subtle` du client web, sous le thème client comme dessus.

use gpui::App;
use selixyyap_theme::{
    backdrop::{BORDER_WASH, MUTED_WASH, Rgba, WASH, laid, oklab_mix, wash},
    theme::Colour,
};

use crate::theme::{backdrop_gradient, base_theme};

const HOVER_LIFT: f32 = 0.0183;

pub(super) struct CardColors {
    pub(super) rest: Colour,
    pub(super) hover: Colour,
    pub(super) head: Colour,
    pub(super) line: Colour,
    pub(super) lower: Colour,
}

impl CardColors {
    pub(super) fn of(cx: &App) -> Self {
        let theme = base_theme(cx);
        let gradient = backdrop_gradient(cx);
        let mixed = |colour: Colour| {
            gradient.map_or(colour, |gradient| {
                oklab_mix(colour.into(), gradient.base.into(), gradient.base_amount).into()
            })
        };
        let lifted = laid(theme.raised.into(), theme.overlay.into(), HOVER_LIFT);
        let line = gradient.map_or(Rgba { a: BORDER_WASH, ..WASH }, |gradient| {
            wash(WASH, BORDER_WASH, gradient.base.into(), gradient.border_amount)
        });
        Self {
            rest: mixed(theme.panel),
            hover: mixed(lifted.into()),
            head: Rgba { a: MUTED_WASH, ..WASH }.into(),
            line: line.into(),
            lower: mixed(theme.chat),
        }
    }
}

pub fn card_rest(cx: &App) -> Colour {
    CardColors::of(cx).rest
}

pub fn base_lower(cx: &App) -> Colour {
    CardColors::of(cx).lower
}

pub fn border_subtle(cx: &App) -> Colour {
    CardColors::of(cx).line
}

pub fn card_head_ground(cx: &App) -> Colour {
    laid(CardColors::of(cx).rest.into(), WASH, MUTED_WASH).into()
}
