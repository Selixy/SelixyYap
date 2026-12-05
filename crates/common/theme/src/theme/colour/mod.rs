mod make;
mod parts;
mod text;

pub use text::{hex, parse};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Colour(u32);

pub(crate) const fn rgb(hex: u32) -> Colour {
    Colour::rgb(hex)
}

pub(crate) const fn rgba(hex: u32) -> Colour {
    Colour::rgba(hex)
}
