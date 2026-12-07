use serde_json::{Value, json};

pub(super) fn plan(interval: u8, usual: u64, nitro: u64) -> Value {
    let price = |amount: u64| {
        json!({
            "country_prices": {
                "country_code": "FR",
                "prices": [{
                    "currency": "eur",
                    "amount": amount,
                    "exponent": 2
                }]
            },
            "payment_source_prices": {}
        })
    };
    json!({
        "interval": interval,
        "interval_count": 1,
        "prices": {
            "0": price(usual),
            "4": price(nitro)
        }
    })
}
