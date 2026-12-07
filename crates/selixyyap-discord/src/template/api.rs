use anyhow::Result;
use reqwest::Method;
use serde_json::{Value, json};

use crate::{
    api::{Api, with_json},
    service::Discord,
};

impl Api {
    pub(super) async fn templates(&self, guild: &str) -> Result<Value> {
        let path = format!("/guilds/{guild}/templates");
        self.json(self.request(Method::GET, &path)).await
    }

    pub(super) async fn create_template(&self, guild: &str, body: &Value) -> Result<Value> {
        let path = format!("/guilds/{guild}/templates");
        self.json(with_json(self.request(Method::POST, &path), body))
            .await
    }

    pub(super) async fn change_template(
        &self,
        method: Method,
        (guild, code): (&str, &str),
        body: Option<&Value>,
    ) -> Result<Value> {
        let path = format!("/guilds/{guild}/templates/{code}");
        let mut request = self.request(method, &path);
        if let Some(body) = body {
            request = with_json(request, body);
        }
        self.json(request).await
    }
}

impl Discord {
    pub async fn templates(&self, guild: &str) -> Result<Value> {
        self.api().templates(guild).await
    }

    pub async fn create_template(&self, guild: &str, name: &str, about: &str) -> Result<Value> {
        let body = json!({ "name": name, "description": about });
        self.api().create_template(guild, &body).await
    }

    pub async fn edit_template(
        &self,
        place: (&str, &str),
        name: &str,
        about: &str,
    ) -> Result<Value> {
        let body = json!({ "name": name, "description": about });
        self.api()
            .change_template(Method::PATCH, place, Some(&body))
            .await
    }

    pub async fn sync_template(&self, guild: &str, code: &str) -> Result<Value> {
        self.api()
            .change_template(Method::PUT, (guild, code), None)
            .await
    }

    pub async fn delete_template(&self, guild: &str, code: &str) -> Result<Value> {
        self.api()
            .change_template(Method::DELETE, (guild, code), None)
            .await
    }
}
