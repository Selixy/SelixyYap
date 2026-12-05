mod apply;
mod layout;
mod lists;
mod text;
mod view;

pub use apply::{apply_motion, apply_preferences};
pub(crate) use apply::{needs_backend, restore};
