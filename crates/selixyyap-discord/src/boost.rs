use anyhow::Result;
use reqwest::Method;
use serde_json::Value;

use crate::{api::Api, service::Discord};

const BOOST_SKU: &str = "590663762298667008";

impl Api {
    async fn boost_slots(&self) -> Result<Value> {
        let path = "/users/@me/guilds/premium/subscription-slots";
        self.json(self.request(Method::GET, path)).await
    }

    pub(crate) async fn subscriptions(&self) -> Result<Value> {
        let path = "/users/@me/billing/subscriptions";
        self.json(self.request(Method::GET, path)).await
    }

    pub(crate) async fn sku_plans(&self, sku: &str, subscription: &Value) -> Result<Value> {
        let mut path = format!("/store/published-listings/skus/{sku}/subscription-plans");
        let mut separator = '?';
        for key in ["country_code", "payment_source_id"] {
            if let Some(value) = subscription[key].as_str() {
                path = format!("{path}{separator}{key}={value}");
                separator = '&';
            }
        }
        self.json(self.request(Method::GET, &path)).await
    }
}

pub struct BoostSources {
    pub slots: Value,
    pub subscription: Value,
    pub plans: Value,
    pub premium: u8,
}

impl Discord {
    pub async fn boost_sources(&self) -> Result<BoostSources> {
        let api = self.api();
        let slots = api.boost_slots().await?;
        let subscription = api.subscriptions().await?[0].take();
        Ok(BoostSources {
            plans: api.sku_plans(BOOST_SKU, &subscription).await?,
            slots,
            subscription,
            premium: self.premium_type(),
        })
    }
}
