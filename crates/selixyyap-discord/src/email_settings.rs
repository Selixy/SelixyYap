use anyhow::{Context, Result};
use reqwest::Method;
use serde_json::{Map, Value, json};

use crate::api::{Api, with_json};

const PATH: &str = "/users/@me/email-settings";

pub const CATEGORIES: [&str; 5] = [
    "communication",
    "social",
    "updates_and_announcements",
    "tips",
    "recommendations_and_events",
];

fn categories(body: &Value) -> Result<Vec<(String, bool)>> {
    let categories = body["categories"]
        .as_object()
        .context("no email categories in Discord's answer")?;
    Ok(categories
        .iter()
        .filter_map(|(name, on)| Some((name.clone(), on.as_bool()?)))
        .collect())
}

impl Api {
    pub async fn email_settings(&self) -> Result<Vec<(String, bool)>> {
        categories(&self.json(self.request(Method::GET, PATH)).await?)
    }

    pub async fn set_email_settings(
        &self,
        changes: &[(String, bool)],
    ) -> Result<Vec<(String, bool)>> {
        let changed: Map<String, Value> = changes
            .iter()
            .map(|(name, on)| (name.clone(), Value::Bool(*on)))
            .collect();
        let body = json!({"settings": {"categories": changed}});
        let request = with_json(self.request(Method::PATCH, PATH), &body);
        categories(&self.json(request).await?)
    }
}

#[cfg(test)]
mod tests {
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    use crate::api::Api;

    #[tokio::test]
    async fn a_category_is_patched_alone_and_the_answer_is_read() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let address = listener.local_addr().expect("an address");
        let sent = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("a request");
            let mut text = String::new();
            let mut chunk = [0; 4096];
            while !text.ends_with("}}}") {
                let got = socket.read(&mut chunk).await.expect("bytes");
                assert!(got > 0, "the request stopped short");
                text.push_str(&String::from_utf8_lossy(&chunk[..got]));
            }
            let body = r#"{"categories":{"social":false,"tips":true},"initialized":true}"#;
            let answer = format!(
                "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            socket.write_all(answer.as_bytes()).await.expect("sent");
            text
        });
        let mut api = Api::anonymous().expect("a client");
        api.base = format!("http://{address}/api/v9");
        let kept = api
            .set_email_settings(&[("social".to_owned(), false)])
            .await
            .expect("changed");
        assert_eq!(
            kept,
            [("social".to_owned(), false), ("tips".to_owned(), true)]
        );
        let sent = sent.await.expect("the request");
        assert!(sent.starts_with("PATCH /api/v9/users/@me/email-settings HTTP/1.1"));
        assert!(sent.ends_with(r#"{"settings":{"categories":{"social":false}}}"#));
    }
}
