use anyhow::Result;
use reqwest::{
    Method,
    header::{HeaderMap, HeaderValue},
};
use serde_json::Value;

use crate::{api::Api, service::Discord};

const NITRO_SKU: &str = "521847234246082599";
const NITRO_BASIC_SKU: &str = "978380684370378762";

pub struct GiftSources {
    pub nitro: Value,
    pub basic: Value,
    pub subscription: Value,
    pub badges: Value,
    pub premium: u8,
}

impl Api {
    async fn own_badges(&self, locale: &str) -> Result<Value> {
        let mut language = HeaderMap::new();
        language.insert("X-Discord-Locale", HeaderValue::from_str(locale)?);
        let request = self.request(Method::GET, "/users/@me/badges");
        self.json(request.headers(language)).await
    }
}

impl Discord {
    pub async fn gift_sources(&self, locale: &str) -> Result<GiftSources> {
        let api = self.api();
        let subscription = api.subscriptions().await?[0].take();
        Ok(GiftSources {
            nitro: api.sku_plans(NITRO_SKU, &subscription).await?,
            basic: api.sku_plans(NITRO_BASIC_SKU, &subscription).await?,
            subscription,
            premium: self.premium_type(),
            badges: api.own_badges(locale).await.unwrap_or_else(|error| {
                tracing::warn!(
                    error = format!("{error:#}"),
                    "could not fetch the gifting badge"
                );
                Value::Null
            }),
        })
    }
}
