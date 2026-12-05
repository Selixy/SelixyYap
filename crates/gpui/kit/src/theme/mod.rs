mod color;
mod ground;
pub mod metrics;
mod scope;
#[expect(
    clippy::module_inception,
    reason = "theme.rs porte le contrat du thème"
)]
mod theme;

pub use color::*;
pub use ground::{
    Level, base_theme, bottom_fade, framed_ground, gradient_layers, ground, input_ground, plain_theme,
    pressed_wash, rounded_ground, sheet_ground, strong_text,
};
pub use scope::{ThemeScope, scoped_theme, standard_dark, standard_light};
pub use theme::*;
