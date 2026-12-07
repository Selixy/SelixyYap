use selixyyap_discord::GiftSources;
use selixyyap_model::gift::{GiftBadge, GiftOffer, GiftPlan, Price};
use serde_json::Value;

use super::offer::unit_price;

const GIFT: &str = "1";
const USUAL: &str = "0";
const GIFTING_BADGE: u64 = 17;
const NITRO: u8 = 2;

fn price(plans: &Value, interval: u8, subscription: &Value) -> Option<Price> {
    let plan = plans
        .as_array()?
        .iter()
        .find(|plan| plan["interval"] == interval && plan["interval_count"] == 1)?;
    let price =
        unit_price(plan, GIFT, subscription).or_else(|| unit_price(plan, USUAL, subscription))?;
    Some(Price {
        amount: price["amount"].as_u64()?,
        exponent: u32::try_from(price["exponent"].as_u64()?).ok()?,
        currency: price["currency"].as_str()?.to_owned(),
    })
}

fn plan(plans: &Value, subscription: &Value) -> Option<GiftPlan> {
    Some(GiftPlan {
        monthly: price(plans, 1, subscription)?,
        yearly: price(plans, 2, subscription)?,
    })
}

fn gift_badge(badges: &Value) -> Option<GiftBadge> {
    let badge = badges["badges"]
        .as_array()?
        .iter()
        .find(|badge| badge["badge_id"] == GIFTING_BADGE)?;
    let tier = badge["tiers"]
        .as_array()?
        .iter()
        .find(|tier| tier["key"] == badge["next_tier"])?;
    let progress = &badge["progress"][0];
    let remaining = progress["threshold"]
        .as_u64()?
        .saturating_sub(progress["current"].as_u64()?);
    Some(GiftBadge {
        remaining: usize::try_from(remaining).ok()?,
        name: tier["name"].as_str()?.to_owned(),
        icon: tier["complex_icon_static_url"]
            .as_str()
            .or_else(|| tier["simple_icon_url"].as_str())
            .map(str::to_owned),
    })
}

fn trial_activated(subscription: &Value, premium: u8) -> bool {
    let running = subscription["trial_ends_at"]
        .as_str()
        .and_then(|stamp| chrono::DateTime::parse_from_rfc3339(stamp).ok())
        .is_some_and(|end| end > chrono::Utc::now());
    premium == NITRO && !subscription["trial_id"].is_null() && running
}

pub(super) fn gift_offer(sources: &GiftSources) -> Option<GiftOffer> {
    Some(GiftOffer {
        nitro: plan(&sources.nitro, &sources.subscription)?,
        basic: plan(&sources.basic, &sources.subscription)?,
        badge: gift_badge(&sources.badges),
        trial_activated: trial_activated(&sources.subscription, sources.premium),
    })
}
