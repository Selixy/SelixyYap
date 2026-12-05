use super::{colours, spread};

#[derive(Clone, Debug, PartialEq)]
pub struct Paint {
    pub key: String,
    pub stops: [u32; 5],
}

impl Paint {
    pub fn of(key: &str) -> Self {
        Self {
            key: key.to_owned(),
            stops: spread(&colours(key)),
        }
    }

    pub fn solid(rgb: u32) -> Self {
        Self {
            key: format!("{rgb:06x}"),
            stops: [rgb; 5],
        }
    }
}
