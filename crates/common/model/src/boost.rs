#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoostOffer {
    pub amount: u64,
    pub exponent: u32,
    pub currency: String,
    pub yearly: bool,
    pub unused: usize,
    pub nitro: bool,
}
