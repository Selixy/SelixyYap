mod ask;
mod link;

pub use ask::{animation, frames, sound};
pub use link::isolate;
#[cfg(test)]
pub(super) use link::{Link, isolate_with};
