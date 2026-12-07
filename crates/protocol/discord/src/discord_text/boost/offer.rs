use selixyyap_model::boost::BoostOffer;
use serde_json::Value;

const YEARLY_PLANS: [&str; 4] = [
    "511651885459963904",
    "511651876987469824",
    "1024422698568122368",
    "590665538238152709",
];

fn yearly(subscription: &Value) -> bool {
    subscription["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["plan_id"].as_str())
        .any(|plan| YEARLY_PLANS.contains(&plan))
}

fn unused(slots: &Value) -> usize {
    slots
        .as_array()
        .into_iter()
        .flatten()
        .filter(|slot| {
            let applied = &slot["premium_guild_subscription"];
            let free = applied.is_null() || applied["ended"] == true;
            free && slot["canceled"] != true
        })
        .count()
}

pub(super) fn unit_price<'a>(
    plan: &'a Value,
    kind: &str,
    subscription: &Value,
) -> Option<&'a Value> {
    let prices = &plan["prices"][kind];
    let source = subscription["payment_source_id"]
        .as_str()
        .map(|source| &prices["payment_source_prices"][source][0])
        .filter(|price| !price.is_null());
    source
        .or_else(|| Some(&prices["country_prices"]["prices"][0]))
        .filter(|price| !price.is_null())
}

pub(super) fn offer(
    slots: &Value,
    subscription: &Value,
    plans: &Value,
    premium: u8,
) -> Option<BoostOffer> {
    let yearly = yearly(subscription);
    let interval = if yearly { 2 } else { 1 };
    let plan = plans
        .as_array()?
        .iter()
        .find(|plan| plan["interval"] == interval && plan["interval_count"] == 1)?;
    let kind = match premium {
        1 => "3",
        2 => "4",
        _ => "0",
    };
    let discounted = unit_price(plan, kind, subscription);
    let nitro = kind != "0" && discounted.is_some();
    let price = discounted.or_else(|| unit_price(plan, "0", subscription))?;
    Some(BoostOffer {
        amount: price["amount"].as_u64()?,
        exponent: u32::try_from(price["exponent"].as_u64()?).ok()?,
        currency: price["currency"].as_str()?.to_owned(),
        yearly,
        unused: unused(slots),
        nitro,
    })
}
