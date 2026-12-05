include!(concat!(env!("OUT_DIR"), "/icons.rs"));

impl Icon {
    pub fn path(self) -> &'static str {
        self.file().0
    }

    pub fn bytes(self) -> &'static [u8] {
        self.file().1
    }
}
