use super::super::weights::{SAME_FIRST_NAME, SAME_NAME, SAME_PHONE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proof {
    Phone,
    Name,
    FirstName,
}

impl Proof {
    pub fn weight(self) -> u32 {
        match self {
            Self::Phone => SAME_PHONE,
            Self::Name => SAME_NAME,
            Self::FirstName => SAME_FIRST_NAME,
        }
    }
}
