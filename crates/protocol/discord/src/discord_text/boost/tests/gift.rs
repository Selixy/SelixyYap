use selixyyap_discord::GiftSources;
use serde_json::{Value, json};

use super::{super::gift::gift_offer, plan::plan};

fn sources(plans: Value, badges: Value) -> GiftSources {
    GiftSources {
        nitro: plans.clone(),
        basic: plans,
        subscription: Value::Null,
        badges,
        premium: 2,
    }
}

#[test]
fn a_gift_takes_the_gift_price_before_the_usual_one() {
    let mut nitro = plan(1, 999, 1013);
    nitro["prices"]["1"] = nitro["prices"]["4"].clone();
    let plans = json!([nitro, plan(2, 10140, 1)]);
    let found = gift_offer(&sources(plans, Value::Null)).expect("an offer");
    assert_eq!(found.nitro.monthly.amount, 1013);
    assert_eq!(found.basic.yearly.amount, 10140);
    assert_eq!(found.badge, None);
    assert!(!found.trial_activated);
}

#[test]
fn a_running_nitro_trial_is_said_on_the_card() {
    let plans = json!([plan(1, 999, 1), plan(2, 10140, 1)]);
    let mut found = sources(plans, Value::Null);
    found.subscription = json!({ "trial_id": "1", "trial_ends_at": "2999-01-01T00:00:00Z" });
    assert!(gift_offer(&found).expect("an offer").trial_activated);
}

#[test]
fn a_missing_yearly_plan_gives_no_gift_offer() {
    let plans = json!([plan(1, 999, 1)]);
    assert_eq!(gift_offer(&sources(plans, Value::Null)), None);
}

#[test]
fn the_gifting_badge_says_how_many_gifts_the_next_tier_takes() {
    let plans = json!([plan(1, 999, 1), plan(2, 10140, 1)]);
    let badges = json!({ "badges": [{
        "badge_id": 17,
        "next_tier": "icon",
        "tiers": [{ "key": "icon", "name": "Icône", "simple_icon_url": "https://x/i.png" }],
        "progress": [{ "current": 1, "threshold": 3 }]
    }] });
    let found = gift_offer(&sources(plans, badges)).expect("an offer");
    let badge = found.badge.expect("a badge");
    assert_eq!((badge.remaining, badge.name.as_str()), (2, "Icône"));
    assert_eq!(badge.icon.as_deref(), Some("https://x/i.png"));
}
