#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Price {
    pub amount: u64,
    pub exponent: u32,
    pub currency: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GiftPlan {
    pub monthly: Price,
    pub yearly: Price,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GiftBadge {
    pub remaining: usize,
    pub name: String,
    pub icon: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GiftOffer {
    pub nitro: GiftPlan,
    pub basic: GiftPlan,
    pub badge: Option<GiftBadge>,
    pub trial_activated: bool,
}
