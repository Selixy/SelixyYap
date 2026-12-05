pub const VICE_CITY: u32 = 23;

const VICE_CITY_ENDS: u64 = 1_803_146_400;
const VICE_CITY_FREE_ENDS: u64 = 1_797_184_800;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Campaign {
    Hidden,
    Locked,
    Selectable,
}

pub fn vice_city(now: u64, nitro: bool) -> Campaign {
    if now >= VICE_CITY_ENDS {
        Campaign::Hidden
    } else if now
        >= if nitro {
            VICE_CITY_ENDS
        } else {
            VICE_CITY_FREE_ENDS
        }
    {
        Campaign::Locked
    } else {
        Campaign::Selectable
    }
}
