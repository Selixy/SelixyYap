use gpui::App;
pub use selixyyap_theme::theme::{Colour, Theme};
use selixyyap_theme::gradient::Gradient;

use super::{ground::Chosen, scope::scoped};

fn default_theme() -> Theme {
    selixyyap_theme::theme::chosen(None, &[]).1
}

pub fn set_theme(cx: &mut App, theme: Theme) {
    let gradient = cx
        .try_global::<Chosen>()
        .and_then(|chosen| chosen.gradient.clone());
    cx.set_global(Chosen::new(theme, gradient));
}

pub fn set_backdrop(cx: &mut App, gradient: Option<Gradient>) {
    let base = cx
        .try_global::<Chosen>()
        .map_or_else(default_theme, |chosen| chosen.base);
    cx.set_global(Chosen::new(base, gradient));
}

pub fn backdrop_gradient(cx: &App) -> Option<&Gradient> {
    cx.try_global::<Chosen>()
        .and_then(|chosen| chosen.gradient.as_ref())
}

pub fn theme(cx: &App) -> Theme {
    scoped().unwrap_or_else(|| {
        cx.try_global::<Chosen>()
            .map_or_else(default_theme, |chosen| chosen.shown)
    })
}
