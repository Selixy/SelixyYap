use selixyyap_core::{boost::BoostOffer, i18n::tr, money};

pub(super) fn per_period(offer: &BoostOffer, count: u64, each: bool) -> String {
    let key = match (offer.yearly, each) {
        (true, true) => "server_settings.checkout.year_each",
        (false, true) => "server_settings.checkout.month_each",
        (true, false) => "server_settings.checkout.year",
        (false, false) => "server_settings.checkout.month",
    };
    let amount = offer.amount.saturating_mul(count);
    tr(key).replace("{price}", &money(amount, offer.exponent, &offer.currency))
}
