#[cfg(feature = "discord")]
mod make;
mod model;
#[cfg(feature = "discord")]
mod presets;
#[cfg(all(test, feature = "discord"))]
mod tests;

#[cfg(feature = "discord")]
pub use make::{of, of_scheme};
pub use model::{Gradient, Overlays};
#[cfg(feature = "discord")]
pub use presets::{Campaign, Preset, VICE_CITY, listed, preset, vice_city};
