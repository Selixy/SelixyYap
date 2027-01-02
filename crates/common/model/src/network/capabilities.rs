use super::Network;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Capabilities {
    pub forward: bool,
    pub spoilers: bool,
    pub categories: bool,
    pub dm_calls: bool,
    pub pins: bool,
    pub search: bool,
    pub group_dms: bool,
    pub threads: bool,
}

impl Network {
    pub const fn capabilities(self) -> Capabilities {
        let discord = matches!(self, Self::Discord);
        Capabilities {
            forward: discord,
            spoilers: discord,
            categories: discord,
            dm_calls: discord,
            pins: discord,
            search: discord,
            group_dms: discord,
            threads: discord,
        }
    }
}
