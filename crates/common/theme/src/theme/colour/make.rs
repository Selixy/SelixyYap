use super::Colour;

impl Colour {
    pub const fn rgb(hex: u32) -> Self {
        Self(0xff00_0000 | hex)
    }

    pub const fn rgba(hex: u32) -> Self {
        Self(hex.rotate_right(8))
    }

    pub const fn from_argb(argb: u32) -> Self {
        Self(argb)
    }

    pub const fn argb(self) -> u32 {
        self.0
    }
}
