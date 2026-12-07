use serde_json::{Value, json};

use super::{super::offer::offer, plan::plan};

#[test]
fn a_yearly_nitro_pays_the_yearly_discounted_price() {
    let plans = json!([plan(1, 499, 349), plan(2, 5069, 3548)]);
    let subscription = json!({
        "items": [{ "plan_id": "511651885459963904" }]
    });
    let slots = json!([
        { "canceled": false, "premium_guild_subscription": null },
        { "canceled": true, "premium_guild_subscription": null },
        { "canceled": false, "premium_guild_subscription": { "ended": false } },
        { "canceled": false, "premium_guild_subscription": null }
    ]);
    let found = offer(&slots, &subscription, &plans, 2).expect("an offer");
    assert_eq!((found.amount, found.yearly), (3548, true));
    assert_eq!((found.unused, found.nitro), (2, true));
}

#[test]
fn without_a_subscription_the_usual_monthly_price_applies() {
    let plans = json!([plan(1, 499, 349), plan(2, 5069, 3548)]);
    let found = offer(&json!([]), &Value::Null, &plans, 0).expect("an offer");
    assert_eq!((found.amount, found.yearly), (499, false));
    assert!(!found.nitro);
}

#[test]
fn no_plan_gives_no_offer() {
    assert_eq!(offer(&json!([]), &Value::Null, &json!([]), 0), None);
}
