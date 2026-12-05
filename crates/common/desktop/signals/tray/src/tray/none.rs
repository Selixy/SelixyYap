use super::{Chosen, Shown};

pub struct Tray;

impl Tray {
    pub fn start(_: Chosen) -> Option<Self> {
        None
    }

    pub fn available(&self) -> bool {
        false
    }

    pub fn show(&self, _: Shown) {}
}
