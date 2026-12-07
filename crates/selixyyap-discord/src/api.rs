use std::fmt::Write as _;
use std::sync::RwLock;

use anyhow::{Context, Result, anyhow, bail};
use reqwest::{Client, Method, RequestBuilder, Response, StatusCode, header};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    captcha::Captcha,
    client,
    limits::{self, Limits, Refusals, Stopped},
    mfa, scheduled_event,
};

const API: &str = "https://discord.com/api/v9";
const WEB_APP: &str = "https://discord.com/app";
const UNAUTHORIZED: &str = "Discord rejected the login. Link Discord again.";
#[derive(Clone, Copy, Debug)]
pub struct Sending<'a> {
    pub nonce: &'a str,
    pub reply: Option<&'a str>,
    pub ping_reply: bool,
    pub silent: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewPoll {
    pub question: String,
    pub answers: Vec<NewAnswer>,
    pub hours: u32,
    pub multiselect: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewAnswer {
    pub text: String,
    pub emoji: Option<String>,
}

impl NewPoll {
    fn body(&self) -> Value {
        let answers: Vec<Value> = self
            .answers
            .iter()
            .map(|answer| {
                let mut media = json!({"text": answer.text});
                match answer.emoji.as_deref().map(|emoji| emoji.split_once(':')) {
                    Some(Some((_, id))) => media["emoji"] = json!({"id": id, "name": ""}),
                    Some(None) => media["emoji"] = json!({"name": answer.emoji}),
                    None => {}
                }
                json!({"poll_media": media})
            })
            .collect();
        json!({
            "question": {"text": self.question},
            "answers": answers,
            "allow_multiselect": self.multiselect,
            "duration": self.hours,
            "layout_type": 1,
        })
    }
}

const SUPPRESS_NOTIFICATIONS: u64 = 1 << 12;
const FORWARD: u64 = 1;
pub const PAGE: usize = 50;

pub const THREAD_PAGE: u32 = 25;

pub const BANS_PAGE: usize = 1000;

#[derive(Debug)]
pub enum MembersSearch {
    Found(Value),
    Indexing(f64),
}

pub const AUDIT_PAGE: usize = 50;
pub const POSTS_PER_ASK: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Span<'a> {
    Latest,
    Before(&'a str),
    After(&'a str),
    Around(&'a str),
}

#[derive(Debug, Deserialize)]
pub struct User {
    pub id: String,
    pub username: String,
    pub global_name: Option<String>,
}

pub struct Upload {
    pub filename: String,
    pub uploaded_filename: String,
}

pub const MAX_FILES: usize = 10;

pub const ACK_BULK_LIMIT: usize = 100;

const MIB: u64 = 1024 * 1024;

pub fn upload_limit(premium_type: u8, premium_tier: Option<u8>) -> u64 {
    let own = match premium_type {
        2 => 500 * MIB,
        1 | 3 => 50 * MIB,
        _ => 20 * MIB,
    };
    let boosted = match premium_tier {
        Some(3) => 100 * MIB,
        Some(2) => 50 * MIB,
        _ => 0,
    };
    own.max(boosted)
}

#[derive(Debug)]
pub struct Refused(pub StatusCode);

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Discord answered {}", self.0)
    }
}

impl std::error::Error for Refused {}

impl Refused {
    pub fn rate_limited(&self) -> bool {
        self.0 == StatusCode::TOO_MANY_REQUESTS
    }

    pub fn gone(&self) -> bool {
        matches!(self.0, StatusCode::NOT_FOUND | StatusCode::GONE)
    }
}

pub struct FilePart<S> {
    pub start: u64,
    pub size: Option<u64>,
    pub chunks: S,
}

fn content_range(value: &str) -> Option<(u64, Option<u64>)> {
    let (range, size) = value.strip_prefix("bytes ")?.split_once('/')?;
    let start = range.split_once('-')?.0.trim().parse().ok()?;
    let size = match size.trim() {
        "*" => None,
        size => Some(size.parse().ok()?),
    };
    Some((start, size))
}

#[derive(Debug)]
pub struct TooLarge;

impl std::fmt::Display for TooLarge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the file is too large")
    }
}

impl std::error::Error for TooLarge {}

#[derive(Debug)]
pub struct Stalled;

impl std::fmt::Display for Stalled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Discord stopped sending the file")
    }
}

impl std::error::Error for Stalled {}

const STALL: std::time::Duration = std::time::Duration::from_secs(20);

#[derive(Debug)]
pub struct DiscordError {
    pub code: u64,
    pub message: String,
    pub field_message: Option<String>,
}

impl std::fmt::Display for DiscordError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "code {}: {}", self.code, self.message)
    }
}

impl std::error::Error for DiscordError {}

pub fn code(error: &anyhow::Error) -> Option<u64> {
    error
        .downcast_ref::<DiscordError>()
        .map(|refusal| refusal.code)
}

pub fn may_work_later(error: &anyhow::Error) -> bool {
    match error.downcast_ref::<Refused>() {
        Some(Refused(status)) => {
            status.is_server_error()
                || matches!(
                    *status,
                    StatusCode::REQUEST_TIMEOUT | StatusCode::TOO_MANY_REQUESTS
                )
        }
        None => {
            error.downcast_ref::<reqwest::Error>().is_some()
                || error.downcast_ref::<Stalled>().is_some()
        }
    }
}

pub struct FileHead {
    pub bytes: Vec<u8>,
    pub left: u64,
    pub content_type: Option<String>,
}

pub struct Api {
    http: Client,
    token: RwLock<String>,
    pub(crate) base: String,
    limits: Limits,
    refusals: Refusals,
    downloads: tokio::sync::Semaphore,
    stall: std::time::Duration,
    hosts: crate::connections::Hosts,
}

const DOWNLOADS: usize = 16;

impl Api {
    pub fn new(token: String) -> Result<Self> {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let http = Client::builder()
            .user_agent(client::user_agent())
            .cookie_provider(crate::cookies::jar())
            .connect_timeout(std::time::Duration::from_secs(15))
            .http2_keep_alive_interval(std::time::Duration::from_secs(10))
            .http2_keep_alive_timeout(std::time::Duration::from_secs(10))
            .http2_keep_alive_while_idle(true)
            .pool_idle_timeout(None)
            .build()
            .context("could not set up HTTPS")?;
        let base = match client::test_server() {
            Some(server) => format!("{server}/api/v9"),
            None => API.to_owned(),
        };
        Ok(Self {
            http,
            token: RwLock::new(token),
            base,
            limits: Limits::default(),
            refusals: Refusals::default(),
            downloads: tokio::sync::Semaphore::new(DOWNLOADS),
            stall: STALL,
            hosts: Default::default(),
        })
    }

    pub async fn preconnect(&self) {
        self.hosts.open(&self.http).await;
    }

    pub fn anonymous() -> Result<Self> {
        Self::new(String::new())
    }

    pub async fn learn_build_number(&self) {
        const READ: usize = 256 << 10;
        if client::test_server().is_some() || client::knows_build_number() {
            return;
        }
        let read = async {
            let mut response = self
                .http
                .get(WEB_APP)
                .header(header::ACCEPT, "text/html")
                .send()
                .await?
                .error_for_status()?;
            let mut page = Vec::new();
            while let Some(chunk) = response.chunk().await? {
                page.extend_from_slice(&chunk);
                let numbered = client::learn_build_number(&page);
                let hashed = crate::version_hash::learn_version_hash(&page);
                if (numbered && hashed) || page.len() >= READ {
                    break;
                }
            }
            anyhow::Ok(())
        };
        match tokio::time::timeout(std::time::Duration::from_secs(10), read).await {
            Ok(Ok(())) if client::knows_build_number() => {
                let number = client::known_build_number();
                let _ =
                    tokio::task::spawn_blocking(move || crate::cache::keep_build_number(number))
                        .await;
            }
            Ok(Ok(())) => tracing::warn!("Discord's web page gave no build number"),
            Ok(Err(error)) => tracing::warn!(%error, "could not read Discord's web page"),
            Err(_) => tracing::warn!("Discord's web page didn't load"),
        }
    }

    pub(crate) fn request(&self, method: Method, path: &str) -> RequestBuilder {
        let request = self
            .http
            .request(method, format!("{}{path}", self.base))
            .header("X-Super-Properties", client::super_properties())
            .header(header::ACCEPT_LANGUAGE, client::ACCEPT_LANGUAGE)
            .header("X-Discord-Locale", client::LOCALE);
        let request = match client::timezone() {
            Some(zone) => request.header("X-Discord-Timezone", zone),
            None => request,
        };
        let request = match mfa::token() {
            Some(confirmed) => request.header("X-Discord-MFA-Authorization", confirmed),
            None => request,
        };
        let token = self.token();
        if token.is_empty() {
            return request;
        }
        request.header(header::AUTHORIZATION, token.as_str())
    }

    fn token(&self) -> std::sync::RwLockReadGuard<'_, String> {
        self.token
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn relogin(&self, token: &str) {
        token.clone_into(
            &mut self
                .token
                .write()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
        );
    }

    pub async fn remote_auth_login(
        &self,
        ticket: &str,
        solved: Option<(&Captcha, &str)>,
    ) -> Result<String> {
        let body = json!({"ticket": ticket});
        let mut request = self.request(Method::POST, "/users/@me/remote-auth/login");
        if let Some((captcha, solution)) = solved {
            for (name, value) in captcha.headers(solution) {
                request = request.header(name, value);
            }
        }
        let answer = self.json(with_json(request, &body)).await?;
        answer["encrypted_token"]
            .as_str()
            .map(str::to_owned)
            .context("Discord didn't hand over the login.")
    }

    pub(crate) async fn answer(
        &self,
        path: &str,
        body: &Value,
        solved: Option<(&Captcha, &str)>,
    ) -> Result<(StatusCode, Value)> {
        let mut request = self.request(Method::POST, path);
        if let Some((captcha, solution)) = solved {
            for (name, value) in captcha.headers(solution) {
                request = request.header(name, value);
            }
        }
        let response = with_json(request, body)
            .send()
            .await
            .context("Can't reach Discord.")?;
        let status = response.status();
        let body = response
            .bytes()
            .await
            .context("could not read Discord's answer")?;
        Ok((status, serde_json::from_slice(&body).unwrap_or(Value::Null)))
    }

    pub async fn logout(&self) -> Result<()> {
        let body = json!({"provider": null, "voip_provider": null});
        self.empty(with_json(self.request(Method::POST, "/auth/logout"), &body))
            .await
    }

    pub async fn me(&self) -> Result<User> {
        let body = self.json(self.request(Method::GET, "/users/@me")).await?;
        serde_json::from_value(body).context("could not understand Discord's answer")
    }

    pub(crate) async fn detectable_games(
        &self,
        file: std::fs::File,
        etag: Option<&str>,
    ) -> Result<GameList> {
        use tokio::io::AsyncWriteExt;
        const LIMIT: u64 = 32 * 1024 * 1024;
        let mut request = self
            .http
            .get(format!("{}/detectables/games-v1.json", crate::ready::cdn()));
        if let Some(etag) = etag {
            request = request.header(header::IF_NONE_MATCH, etag);
        }
        let mut response = request.send().await.context("Can't reach Discord.")?;
        if response.status() == StatusCode::NOT_MODIFIED {
            return Ok(GameList::Unchanged);
        }
        if !response.status().is_success() {
            return Err(Refused(response.status()).into());
        }
        let etag = response
            .headers()
            .get(header::ETAG)
            .and_then(|etag| etag.to_str().ok())
            .map(str::to_owned);
        let mut file = tokio::fs::File::from_std(file);
        let mut size = 0;
        while let Some(chunk) = response.chunk().await? {
            size += chunk.len() as u64;
            if size > LIMIT {
                bail!("game catalogue exceeds 32 MiB");
            }
            file.write_all(&chunk).await?;
        }
        file.flush().await?;
        Ok(GameList::Written(etag))
    }

    #[cfg(target_os = "linux")]
    pub(crate) async fn rpc_application(&self, id: &str) -> Result<Value> {
        let path = format!("/oauth2/applications/{id}/rpc");
        self.json(self.request(Method::GET, &path)).await
    }

    #[cfg(target_os = "linux")]
    pub(crate) async fn rpc_external_assets(&self, id: &str, urls: &[&str]) -> Result<Value> {
        let path = format!("/applications/{id}/external-assets");
        self.json(with_json(
            self.request(Method::POST, &path),
            &json!({"urls": urls}),
        ))
        .await
    }

    #[cfg(target_os = "linux")]
    pub(crate) async fn rpc_assets(&self, id: &str) -> Result<Value> {
        let path = format!("/oauth2/applications/{id}/assets");
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn messages(&self, channel: &str, span: Span<'_>) -> Result<Vec<Value>> {
        let mut path = format!("/channels/{channel}/messages?limit={PAGE}");
        let from = match span {
            Span::Latest => None,
            Span::Before(id) => Some(("before", id)),
            Span::After(id) => Some(("after", id)),
            Span::Around(id) => Some(("around", id)),
        };
        if let Some((side, id)) = from {
            let _ = write!(path, "&{side}={id}");
        }
        match self.json(self.request(Method::GET, &path)).await? {
            Value::Array(messages) => Ok(messages),
            _ => bail!("could not understand Discord's answer"),
        }
    }

    pub async fn message(&self, channel: &str, id: &str) -> Result<Option<Value>> {
        let path = format!("/channels/{channel}/messages?limit=1&around={id}");
        match self.json(self.request(Method::GET, &path)).await? {
            Value::Array(messages) => Ok(messages
                .into_iter()
                .find(|message| message["id"].as_str() == Some(id))),
            _ => bail!("could not understand Discord's answer"),
        }
    }

    pub async fn interact(&self, body: &Value, again: bool) -> Result<()> {
        let request = with_json(self.request(Method::POST, "/interactions"), body);
        self.send_request(request, again).await.map(drop)
    }

    pub async fn send(
        &self,
        guild: Option<&str>,
        channel: &str,
        content: &str,
        options: Sending<'_>,
        uploads: &[Upload],
    ) -> Result<Value> {
        let mut body = message_body(content, options.nonce);
        if options.silent {
            body["flags"] = SUPPRESS_NOTIFICATIONS.into();
        }
        if !uploads.is_empty() {
            body["attachments"] = attachments(uploads);
        }
        if let Some(reply) = options.reply {
            body["message_reference"] = json!({
                "guild_id": guild,
                "channel_id": channel,
                "message_id": reply,
                "type": 0,
            });
            if !options.ping_reply {
                body["allowed_mentions"] = json!({
                    "parse": ["users", "roles", "everyone"],
                    "replied_user": false,
                });
            }
        }
        let path = format!("/channels/{channel}/messages");
        self.json(with_json(self.request(Method::POST, &path), &body))
            .await
    }

    pub async fn send_poll(&self, channel: &str, poll: &NewPoll, nonce: &str) -> Result<Value> {
        let mut body = message_body("", nonce);
        body["poll"] = poll.body();
        let path = format!("/channels/{channel}/messages");
        self.json(with_json(self.request(Method::POST, &path), &body))
            .await
    }

    pub async fn send_sticker(&self, channel: &str, sticker: &str, nonce: &str) -> Result<Value> {
        let mut body = message_body("", nonce);
        body["sticker_ids"] = json!([sticker]);
        let path = format!("/channels/{channel}/messages");
        self.json(with_json(self.request(Method::POST, &path), &body))
            .await
    }

    pub async fn send_from(
        &self,
        place: &str,
        channel: &str,
        content: &str,
        nonce: &str,
        silent: bool,
    ) -> Result<Value> {
        let mut body = message_body(content, nonce);
        if silent {
            body["flags"] = SUPPRESS_NOTIFICATIONS.into();
        }
        let path = format!("/channels/{channel}/messages");
        let request = with_json(self.request(Method::POST, &path), &body)
            .header("X-Context-Properties", context(place));
        self.json(request).await
    }

    pub async fn forward(
        &self,
        guild: Option<&str>,
        channel: &str,
        id: &str,
        target: &str,
        nonce: &str,
        silent: bool,
    ) -> Result<Value> {
        let mut body = message_body("", nonce);
        if silent {
            body["flags"] = SUPPRESS_NOTIFICATIONS.into();
        }
        body["message_reference"] = json!({
            "guild_id": guild,
            "channel_id": channel,
            "message_id": id,
            "type": FORWARD,
        });
        let path = format!("/channels/{target}/messages");
        let request = with_json(self.request(Method::POST, &path), &body)
            .header("X-Context-Properties", context("forwarding"));
        self.json(request).await
    }

    pub async fn profile(&self, user: &str, guild: Option<&str>) -> Result<Value> {
        let mut path = format!(
            "/users/{user}/profile?with_mutual_guilds=true&with_mutual_friends=true&with_mutual_friends_count=false"
        );
        if let Some(guild) = guild {
            let _ = write!(path, "&guild_id={guild}");
        }
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn activity_feed(&self, refresh_token: Option<&str>) -> Result<Value> {
        let mut path =
            "/content-inventory/users/@me?for_game_profile=false&feature=inbox".to_owned();
        if let Some(token) = refresh_token {
            let _ = write!(path, "&refresh_token={}", encode(token));
        }
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn auth_sessions(&self) -> Result<Value> {
        self.json(self.request(Method::GET, "/auth/sessions"))
            .await
    }

    pub async fn safety_hub(&self) -> Result<Value> {
        self.json(self.request(Method::GET, "/safety-hub/@me"))
            .await
    }

    pub async fn badges(&self, user: &str) -> Result<Value> {
        self.json(self.request(Method::GET, &format!("/users/{user}/badges")))
            .await
    }

    pub async fn collectibles_product(&self, sku: &str) -> Result<Value> {
        self.json(self.request(Method::GET, &format!("/collectibles-products/{sku}")))
            .await
    }

    pub async fn outbox(&self, user: &str) -> Result<Value> {
        let path = format!("/content-inventory/users/{user}/outbox");
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn games(&self, ids: &[&str]) -> Result<Value> {
        let query: Vec<_> = ids.iter().map(|id| format!("game_ids={id}")).collect();
        let path = format!("/games?{}", query.join("&"));
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn wishlist(&self, id: &str) -> Result<Value> {
        let path = format!("/wishlists/{id}?source=user_profile");
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn public_applications(&self, ids: &[&str]) -> Result<Value> {
        let query: Vec<_> = ids
            .iter()
            .map(|id| format!("application_ids={id}"))
            .collect();
        let path = format!("/applications/public?{}", query.join("&"));
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn command_index(&self, resource: &str) -> Result<Option<Value>> {
        let path = format!("/{resource}/application-command-index");
        let response = self.execute(self.request(Method::GET, &path)).await?;
        if response.status() == StatusCode::ACCEPTED {
            return Ok(None);
        }
        let body = response
            .bytes()
            .await
            .context("could not read Discord's answer")?;
        Ok(Some(
            serde_json::from_slice(&body).context("could not understand Discord's answer")?,
        ))
    }

    pub async fn request_previews(&self, channels: &[String]) -> Result<Value> {
        let query: Vec<_> = channels
            .iter()
            .map(|channel| format!("channel_ids={channel}"))
            .collect();
        let path = format!(
            "/users/@me/message-requests/supplemental-data?{}",
            query.join("&")
        );
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn accept_request(&self, channel: &str) -> Result<()> {
        let path = format!("/channels/{channel}/recipients/@me");
        let body = json!({"consent_status": 2});
        self.empty(with_json(self.request(Method::PUT, &path), &body))
            .await
    }

    pub async fn ignore_request(&self, channel: &str) -> Result<()> {
        let path = format!("/channels/{channel}/recipients/@me");
        self.empty(self.request(Method::DELETE, &path)).await
    }

    pub async fn upload(
        &self,
        channel: &str,
        filename: &str,
        data: Vec<u8>,
        progress: Option<std::sync::Arc<crate::upload_progress::UploadProgress>>,
    ) -> Result<Upload> {
        let path = format!("/channels/{channel}/attachments");
        let body = json!({"files": [{
            "id": "0",
            "filename": filename,
            "file_size": data.len(),
            "is_clip": false,
        }]});
        let answer = self
            .json(with_json(self.request(Method::POST, &path), &body))
            .await?;
        let target = &answer["attachments"][0];
        let (Some(url), Some(uploaded_filename)) = (
            target["upload_url"].as_str(),
            target["upload_filename"].as_str(),
        ) else {
            bail!("could not understand Discord's answer");
        };
        let response = self
            .http
            .put(url)
            .header(header::CONTENT_LENGTH, data.len())
            .body(reqwest::Body::wrap_stream(crate::upload_progress::chunks(
                data, progress,
            )))
            .send()
            .await
            .context("Can't reach Discord's file storage.")?;
        if !response.status().is_success() {
            bail!("Discord's file storage answered {}.", response.status());
        }
        Ok(Upload {
            filename: filename.to_owned(),
            uploaded_filename: uploaded_filename.to_owned(),
        })
    }

    pub async fn discard(&self, upload: &Upload) -> Result<()> {
        let name: Vec<_> = upload.uploaded_filename.split('/').map(encode).collect();
        let path = format!("/attachments/{}", name.join("/"));
        self.empty(self.request(Method::DELETE, &path)).await
    }

    pub async fn edit(&self, channel: &str, message: &str, content: &str) -> Result<Value> {
        let path = format!("/channels/{channel}/messages/{message}");
        let body = json!({"content": content});
        self.json(with_json(self.request(Method::PATCH, &path), &body))
            .await
    }

    pub async fn delete(&self, channel: &str, message: &str) -> Result<()> {
        let path = format!("/channels/{channel}/messages/{message}");
        match self.empty(self.request(Method::DELETE, &path)).await {
            Err(error)
                if error
                    .downcast_ref::<Refused>()
                    .is_some_and(|refused| refused.0 == StatusCode::NOT_FOUND) =>
            {
                Ok(())
            }
            deleted => deleted,
        }
    }

    pub async fn ack(&self, channel: &str, message: &str) -> Result<()> {
        let path = format!("/channels/{channel}/messages/{message}/ack");
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let days = (crate::message::snowflake_at(now) >> 22) / 86_400_000;
        let body = json!({"token": null, "last_viewed": days});
        self.json(with_json(self.request(Method::POST, &path), &body))
            .await
            .map(drop)
    }

    pub async fn ack_manual(&self, channel: &str, message: &str, mentions: u64) -> Result<()> {
        let path = format!("/channels/{channel}/messages/{message}/ack");
        let body = json!({"manual": true, "mention_count": mentions});
        self.json(with_json(self.request(Method::POST, &path), &body))
            .await
            .map(drop)
    }

    pub async fn ack_bulk(&self, reads: &[(String, String)]) -> Result<()> {
        let read_states: Vec<Value> = reads
            .iter()
            .map(|(channel, message)| json!({"channel_id": channel, "message_id": message}))
            .collect();
        let body = json!({"read_states": read_states});
        self.empty(with_json(
            self.request(Method::POST, "/read-states/ack-bulk"),
            &body,
        ))
        .await
    }

    pub async fn react(&self, channel: &str, message: &str, emoji: &str, add: bool) -> Result<()> {
        let path = format!(
            "/channels/{channel}/messages/{message}/reactions/{}/@me?location=Message&type=0",
            encode(emoji)
        );
        let method = if add { Method::PUT } else { Method::DELETE };
        self.empty(self.request(method, &path)).await
    }

    pub async fn remove_reaction(
        &self,
        channel: &str,
        message: &str,
        emoji: &str,
        user: &str,
    ) -> Result<()> {
        let path = format!(
            "/channels/{channel}/messages/{message}/reactions/{}/0/{user}?location=Message&burst=false",
            encode(emoji)
        );
        self.empty(self.request(Method::DELETE, &path)).await
    }

    pub async fn reactors(
        &self,
        channel: &str,
        message: &str,
        emoji: &str,
        after: Option<&str>,
        limit: u32,
    ) -> Result<Vec<Value>> {
        let mut path = format!(
            "/channels/{channel}/messages/{message}/reactions/{}?limit={limit}&type=0",
            encode(emoji)
        );
        if let Some(after) = after {
            let _ = write!(path, "&after={after}");
        }
        match self.json(self.request(Method::GET, &path)).await? {
            Value::Array(users) => Ok(users),
            _ => bail!("could not understand Discord's answer"),
        }
    }

    pub async fn vote(&self, channel: &str, message: &str, answers: &[u64]) -> Result<()> {
        let path = format!("/channels/{channel}/polls/{message}/answers/@me");
        let body = json!({"answer_ids": answers});
        self.empty(with_json(self.request(Method::PUT, &path), &body))
            .await
    }

    pub async fn end_poll(&self, channel: &str, message: &str) -> Result<()> {
        let path = format!("/channels/{channel}/polls/{message}/expire");
        self.empty(self.request(Method::POST, &path)).await
    }

    pub async fn voters(
        &self,
        channel: &str,
        message: &str,
        answer: u64,
        after: Option<&str>,
        limit: u32,
    ) -> Result<Vec<Value>> {
        let mut path =
            format!("/channels/{channel}/polls/{message}/answers/{answer}?limit={limit}");
        if let Some(after) = after {
            let _ = write!(path, "&after={after}");
        }
        match self.json(self.request(Method::GET, &path)).await? {
            Value::Object(mut answer) => match answer.remove("users") {
                Some(Value::Array(users)) => Ok(users),
                _ => bail!("could not understand Discord's answer"),
            },
            _ => bail!("could not understand Discord's answer"),
        }
    }

    pub async fn open_dm(&self, user: &str) -> Result<String> {
        let body = json!({"recipients": [user]});
        let channel = self
            .json(with_json(
                self.request(Method::POST, "/users/@me/channels"),
                &body,
            ))
            .await?;
        channel["id"]
            .as_str()
            .map(str::to_owned)
            .context("Discord didn't open the DM.")
    }

    pub async fn create_group(&self, recipients: &[String]) -> Result<String> {
        let body = json!({"recipients": recipients});
        let channel = self
            .json(with_json(
                self.request(Method::POST, "/users/@me/channels"),
                &body,
            ))
            .await?;
        channel["id"]
            .as_str()
            .map(str::to_owned)
            .context("Discord didn't make the group.")
    }

    pub async fn add_recipient(&self, channel: &str, user: &str) -> Result<()> {
        let path = format!("/channels/{channel}/recipients/{user}");
        self.empty(with_json(self.request(Method::PUT, &path), &json!({})))
            .await
    }

    pub async fn pin(&self, channel: &str, message: &str, pinned: bool) -> Result<()> {
        let path = format!("/channels/{channel}/messages/pins/{message}");
        let method = if pinned { Method::PUT } else { Method::DELETE };
        self.empty(self.request(method, &path)).await
    }

    pub async fn pins(&self, channel: &str) -> Result<Vec<Value>> {
        let path = format!("/channels/{channel}/messages/pins?limit={PAGE}");
        let mut answer = self.json(self.request(Method::GET, &path)).await?;
        match answer["items"].take() {
            Value::Array(items) => Ok(items
                .into_iter()
                .map(|mut item| item["message"].take())
                .collect()),
            _ => bail!("could not understand Discord's answer"),
        }
    }

    pub async fn search(
        &self,
        guild: Option<&str>,
        channel: &str,
        params: &[(&str, String)],
        offset: u32,
    ) -> Result<Value> {
        let mut query = String::new();
        for (name, value) in params {
            let _ = write!(query, "{name}={}&", encode(value));
        }
        let _ = write!(query, "offset={offset}");
        let path = match guild {
            Some(guild) => format!("/guilds/{guild}/messages/search?{query}"),
            None => format!("/channels/{channel}/messages/search?{query}"),
        };
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn recent_mentions(&self) -> Result<Value> {
        let path = "/users/@me/mentions?limit=25&roles=true&everyone=true";
        self.json(self.request(Method::GET, path)).await
    }

    pub async fn delete_mention(&self, message: &str) -> Result<()> {
        let path = format!("/users/@me/mentions/{message}");
        self.empty(self.request(Method::DELETE, &path)).await
    }

    pub async fn search_threads(
        &self,
        channel: &str,
        name: Option<&str>,
        offset: u32,
    ) -> Result<Value> {
        let path = match name {
            Some(name) => format!(
                "/channels/{channel}/threads/search?name={}&tag_setting=match_some",
                encode(name)
            ),
            None => format!(
                "/channels/{channel}/threads/search?archived=true&sort_by=last_message_time\
                 &sort_order=desc&limit={THREAD_PAGE}&tag_setting=match_some&offset={offset}"
            ),
        };
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn create_thread(
        &self,
        channel: &str,
        message: Option<&str>,
        body: &Value,
    ) -> Result<Value> {
        let path = match message {
            Some(message) => format!("/channels/{channel}/messages/{message}/threads"),
            None => format!("/channels/{channel}/threads"),
        };
        self.json(with_json(self.request(Method::POST, &path), body))
            .await
    }

    pub async fn create_post(
        &self,
        forum: &str,
        title: &str,
        archive_after: u16,
        tags: &[String],
        content: &str,
        uploads: &[Upload],
    ) -> Result<Value> {
        let path = format!("/channels/{forum}/threads?use_nested_fields=true");
        self.json(with_json(
            self.request(Method::POST, &path),
            &post_body(title, archive_after, tags, content, uploads),
        ))
        .await
    }

    pub async fn post_data(&self, forum: &str, posts: &[&str]) -> Result<Value> {
        let path = format!("/channels/{forum}/post-data");
        let body = serde_json::json!({ "thread_ids": posts });
        self.json(with_json(self.request(Method::POST, &path), &body))
            .await
    }

    pub async fn thread_member(&self, thread: &str, join: bool, location: &str) -> Result<()> {
        let path = format!(
            "/channels/{thread}/thread-members/@me?location={}",
            encode(location)
        );
        let method = if join { Method::POST } else { Method::DELETE };
        self.empty(self.request(method, &path)).await
    }

    pub async fn typing(&self, channel: &str) -> Result<()> {
        let path = format!("/channels/{channel}/typing");
        self.empty(self.request(Method::POST, &path)).await
    }

    pub async fn add_friend(&self, user: &str, place: &str) -> Result<()> {
        let path = format!("/users/@me/relationships/{user}");
        let request = with_json(self.request(Method::PUT, &path), &json!({}));
        self.empty(request.header("X-Context-Properties", context(place)))
            .await
    }

    pub async fn accept_friend(&self, user: &str, place: &str) -> Result<()> {
        let path = format!("/users/@me/relationships/{user}");
        let body = json!({ "confirm_stranger_request": true });
        let request = with_json(self.request(Method::PUT, &path), &body);
        self.empty(request.header("X-Context-Properties", context(place)))
            .await
    }

    pub async fn add_friend_by_username(&self, username: &str) -> Result<()> {
        let body = json!({"username": username, "discriminator": null});
        let request = with_json(
            self.request(Method::POST, "/users/@me/relationships"),
            &body,
        );
        self.empty(request.header("X-Context-Properties", context("Add Friend")))
            .await
    }

    pub async fn gifs_trending(&self) -> Result<Value> {
        let path = format!(
            "/gifs/trending?media_format={}&locale={}",
            crate::gifs::MEDIA_FORMAT,
            crate::gifs::LOCALE
        );
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn gifs_trending_gifs(&self) -> Result<Value> {
        let path = format!(
            "/gifs/trending-gifs?media_format={}&locale={}",
            crate::gifs::MEDIA_FORMAT,
            crate::gifs::LOCALE
        );
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn gifs_search(&self, query: &str) -> Result<Value> {
        let path = format!(
            "/gifs/search?q={}&media_format={}&locale={}",
            encode(query),
            crate::gifs::MEDIA_FORMAT,
            crate::gifs::LOCALE
        );
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn gifs_suggest(&self, query: &str, limit: u32) -> Result<Value> {
        let path = format!(
            "/gifs/suggest?q={}&limit={limit}&locale={}",
            encode(query),
            crate::gifs::LOCALE
        );
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn gif_select(&self, id: &str, query: &str) -> Result<()> {
        let body = json!({"id": id, "q": query});
        self.empty(with_json(self.request(Method::POST, "/gifs/select"), &body))
            .await
    }

    pub async fn user_settings(&self) -> Result<String> {
        let answer = self
            .json(self.request(Method::GET, "/users/@me/settings-proto/1"))
            .await?;
        Ok(answer["settings"].as_str().unwrap_or_default().to_owned())
    }

    pub async fn set_user_settings(&self, settings: &str) -> Result<()> {
        let body = json!({"settings": settings});
        self.json(with_json(
            self.request(Method::PATCH, "/users/@me/settings-proto/1"),
            &body,
        ))
        .await
        .map(drop)
    }

    pub async fn frecency_settings(&self) -> Result<String> {
        let answer = self
            .json(self.request(Method::GET, "/users/@me/settings-proto/2"))
            .await?;
        Ok(answer["settings"].as_str().unwrap_or_default().to_owned())
    }

    pub async fn set_frecency_settings(&self, settings: &str) -> Result<()> {
        let body = json!({"settings": settings});
        self.json(with_json(
            self.request(Method::PATCH, "/users/@me/settings-proto/2"),
            &body,
        ))
        .await
        .map(drop)
    }

    pub(crate) async fn connections(&self) -> Result<Value> {
        self.json(self.request(Method::GET, "/users/@me/connections"))
            .await
    }

    pub(crate) async fn spotify_access_token(&self, id: &str) -> Result<String> {
        let path = format!("/users/@me/connections/spotify/{}/access-token", encode(id));
        let answer = self.json(self.request(Method::GET, &path)).await?;
        answer["access_token"]
            .as_str()
            .map(str::to_owned)
            .context("Discord's answer had no token")
    }

    pub async fn remove_relationship(&self, user: &str, place: &str) -> Result<()> {
        let path = format!("/users/@me/relationships/{user}");
        let request = self.request(Method::DELETE, &path);
        self.empty(request.header("X-Context-Properties", context(place)))
            .await
    }

    pub async fn block(&self, user: &str, place: &str) -> Result<()> {
        let path = format!("/users/@me/relationships/{user}");
        let request = with_json(self.request(Method::PUT, &path), &json!({"type": 2}));
        self.empty(request.header("X-Context-Properties", context(place)))
            .await
    }

    pub async fn ignore(&self, user: &str, ignore: bool) -> Result<()> {
        let path = format!("/users/@me/relationships/{user}/ignore");
        let method = if ignore { Method::PUT } else { Method::DELETE };
        self.empty(self.request(method, &path)).await
    }

    pub async fn set_friend_nickname(&self, user: &str, nickname: &str) -> Result<()> {
        let path = format!("/users/@me/relationships/{user}");
        let nickname = (!nickname.is_empty()).then_some(nickname);
        let body = json!({"nickname": nickname});
        self.empty(with_json(self.request(Method::PATCH, &path), &body))
            .await
    }

    pub async fn note(&self, user: &str) -> Result<String> {
        let path = format!("/users/@me/notes/{user}");
        match self.json(self.request(Method::GET, &path)).await {
            Ok(answer) => Ok(answer["note"].as_str().unwrap_or_default().to_owned()),
            Err(error)
                if matches!(
                    error.downcast_ref::<Refused>(),
                    Some(Refused(StatusCode::NOT_FOUND))
                ) =>
            {
                Ok(String::new())
            }
            Err(error) => Err(error),
        }
    }

    pub async fn set_note(&self, user: &str, note: &str) -> Result<()> {
        let path = format!("/users/@me/notes/{user}");
        let body = json!({"note": note});
        self.empty(with_json(self.request(Method::PUT, &path), &body))
            .await
    }

    pub async fn close_dm(&self, channel: &str) -> Result<()> {
        let path = format!("/channels/{channel}");
        self.json(self.request(Method::DELETE, &path))
            .await
            .map(drop)
    }

    pub async fn leave_group(&self, channel: &str, silent: bool) -> Result<()> {
        let path = format!("/channels/{channel}?silent={silent}");
        self.json(self.request(Method::DELETE, &path))
            .await
            .map(drop)
    }

    pub async fn guild_settings(&self, guild: &str, body: &Value) -> Result<()> {
        let path = format!("/users/@me/guilds/{guild}/settings");
        self.json(with_json(self.request(Method::PATCH, &path), body))
            .await
            .map(drop)
    }

    pub async fn guilds_settings(&self, body: &Value) -> Result<()> {
        self.json(with_json(
            self.request(Method::PATCH, "/users/@me/guilds/settings"),
            body,
        ))
        .await
        .map(drop)
    }

    pub async fn set_member_nick(&self, guild: &str, user: Option<&str>, nick: &str) -> Result<()> {
        let path = format!("/guilds/{guild}/members/{}", user.unwrap_or("@me"));
        let body = json!({"nick": (!nick.is_empty()).then_some(nick)});
        self.empty(with_json(self.request(Method::PATCH, &path), &body))
            .await
    }

    pub async fn modify_member_me(&self, guild: &str, body: &Value) -> Result<Value> {
        let path = format!("/guilds/{guild}/members/@me");
        self.json(with_json(self.request(Method::PATCH, &path), body))
            .await
    }

    pub async fn modify_guild_profile(&self, guild: &str, body: &Value) -> Result<Value> {
        let path = format!("/guilds/{guild}/profile/@me");
        self.json(with_json(self.request(Method::PATCH, &path), body))
            .await
    }

    pub async fn finish_mfa(
        &self,
        ticket: &str,
        method: mfa::Method,
        data: &str,
    ) -> Result<String> {
        let body = json!({"ticket": ticket, "mfa_type": method.name(), "data": data});
        let answer = self
            .json(with_json(self.request(Method::POST, "/mfa/finish"), &body))
            .await?;
        answer["token"]
            .as_str()
            .map(str::to_owned)
            .context("Discord gave no token for the confirmation")
    }

    pub async fn send_mfa_sms(&self, ticket: &str) -> Result<String> {
        let body = json!({"ticket": ticket});
        let answer = self
            .json(with_json(
                self.request(Method::POST, "/auth/mfa/sms/send"),
                &body,
            ))
            .await?;
        Ok(answer["phone"].as_str().unwrap_or_default().to_owned())
    }

    pub async fn server_profile(&self, guild: &str) -> Result<Value> {
        let path = format!("/guilds/{guild}/profile");
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn modify_server_profile(&self, guild: &str, body: &Value) -> Result<Value> {
        let path = format!("/guilds/{guild}/profile");
        self.json(with_json(self.request(Method::PATCH, &path), body))
            .await
    }

    pub async fn guild(&self, guild: &str) -> Result<Value> {
        self.json(self.request(Method::GET, &format!("/guilds/{guild}")))
            .await
    }

    pub async fn modify_guild(&self, guild: &str, body: &Value) -> Result<Value> {
        let path = format!("/guilds/{guild}");
        self.json(with_json(self.request(Method::PATCH, &path), body))
            .await
    }

    pub async fn bans(&self, guild: &str, after: Option<&str>) -> Result<Value> {
        let mut path = format!("/guilds/{guild}/bans?limit={BANS_PAGE}");
        if let Some(after) = after {
            let _ = write!(path, "&after={after}");
        }
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn search_bans(
        &self,
        guild: &str,
        query: Option<&str>,
        user_ids: &[String],
    ) -> Result<Value> {
        let mut path = format!("/guilds/{guild}/bans/search?limit=10");
        if let Some(query) = query {
            let _ = write!(path, "&query={}", encode(query));
        }
        for id in user_ids {
            let _ = write!(path, "&user_ids={}", encode(id));
        }
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn unban(&self, guild: &str, user: &str) -> Result<()> {
        let path = format!("/guilds/{guild}/bans/{user}");
        self.empty(self.request(Method::DELETE, &path)).await
    }

    pub async fn audit_log(
        &self,
        guild: &str,
        before: Option<&str>,
        user: Option<&str>,
        action: Option<u16>,
    ) -> Result<Value> {
        let mut path = format!("/guilds/{guild}/audit-logs?limit={AUDIT_PAGE}");
        if let Some(before) = before {
            let _ = write!(path, "&before={}", encode(before));
        }
        if let Some(user) = user {
            let _ = write!(path, "&user_id={}", encode(user));
        }
        if let Some(action) = action {
            let _ = write!(path, "&action_type={action}");
        }
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn search_members(&self, guild: &str, body: &Value) -> Result<MembersSearch> {
        let path = format!("/guilds/{guild}/members-search");
        let response = self
            .execute(with_json(self.request(Method::POST, &path), body))
            .await?;
        let indexing = response.status() == StatusCode::ACCEPTED;
        let body = response
            .bytes()
            .await
            .context("could not read Discord's answer")?;
        let body: Value =
            serde_json::from_slice(&body).context("could not understand Discord's answer")?;
        Ok(if indexing {
            MembersSearch::Indexing(body["retry_after"].as_f64().unwrap_or(5.0))
        } else {
            MembersSearch::Found(body)
        })
    }

    pub async fn guild_invites(&self, guild: &str) -> Result<Value> {
        let path = format!("/guilds/{guild}/invites");
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn revoke_invite(&self, code: &str) -> Result<()> {
        let path = format!("/invites/{}", encode(code));
        self.empty(self.request(Method::DELETE, &path)).await
    }

    pub async fn guild_emojis(&self, guild: &str) -> Result<Value> {
        let path = format!("/guilds/{guild}/emojis");
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn guild_preview(&self, guild: &str) -> Result<Value> {
        let path = format!("/guilds/{guild}/preview");
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn create_emoji(&self, guild: &str, name: &str, image: &str) -> Result<Value> {
        let path = format!("/guilds/{guild}/emojis");
        let body = json!({"name": name, "image": image});
        self.json(with_json(self.request(Method::POST, &path), &body))
            .await
    }

    pub async fn rename_emoji(&self, guild: &str, emoji: &str, name: &str) -> Result<Value> {
        let path = format!("/guilds/{guild}/emojis/{emoji}");
        let body = json!({ "name": name });
        self.json(with_json(self.request(Method::PATCH, &path), &body))
            .await
    }

    pub async fn delete_emoji(&self, guild: &str, emoji: &str) -> Result<()> {
        let path = format!("/guilds/{guild}/emojis/{emoji}");
        self.empty(self.request(Method::DELETE, &path)).await
    }

    pub async fn sticker_packs(&self) -> Result<Value> {
        self.json(self.request(Method::GET, "/sticker-packs")).await
    }

    pub async fn guild_stickers(&self, guild: &str) -> Result<Value> {
        let path = format!("/guilds/{guild}/stickers");
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn create_sticker(
        &self,
        guild: &str,
        fields: [(&str, &str); 3],
        file: (&str, &str, &[u8]),
    ) -> Result<Value> {
        let path = format!("/guilds/{guild}/stickers");
        let (content_type, body) = form(&fields, file);
        self.json(
            self.request(Method::POST, &path)
                .header(header::CONTENT_TYPE, content_type)
                .body(body),
        )
        .await
    }

    pub async fn edit_sticker(&self, guild: &str, sticker: &str, body: &Value) -> Result<Value> {
        let path = format!("/guilds/{guild}/stickers/{sticker}");
        self.json(with_json(self.request(Method::PATCH, &path), body))
            .await
    }

    pub async fn delete_sticker(&self, guild: &str, sticker: &str) -> Result<()> {
        let path = format!("/guilds/{guild}/stickers/{sticker}");
        self.empty(self.request(Method::DELETE, &path)).await
    }

    pub async fn incident_actions(&self, guild: &str, body: &Value) -> Result<Value> {
        let path = format!("/guilds/{guild}/incident-actions");
        self.json(with_json(self.request(Method::PUT, &path), body))
            .await
    }

    pub async fn set_mfa_level(&self, guild: &str, level: u8) -> Result<Value> {
        let path = format!("/guilds/{guild}/mfa");
        self.json(with_json(
            self.request(Method::POST, &path),
            &json!({ "level": level }),
        ))
        .await
    }

    pub async fn delete_guild(&self, guild: &str) -> Result<()> {
        let path = format!("/guilds/{guild}/delete");
        self.empty(self.request(Method::POST, &path)).await
    }

    pub async fn transfer_guild(&self, guild: &str, owner: &str, code: Option<&str>) -> Result<()> {
        let path = format!("/guilds/{guild}");
        self.empty(with_json(
            self.request(Method::PATCH, &path),
            &json!({ "owner_id": owner, "code": code }),
        ))
        .await
    }

    pub async fn send_guild_pincode(&self, guild: &str) -> Result<()> {
        let path = format!("/guilds/{guild}/pincode");
        self.empty(self.request(Method::PUT, &path)).await
    }

    pub async fn role_member_counts(&self, guild: &str) -> Result<Value> {
        let path = format!("/guilds/{guild}/roles/member-counts");
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn create_role(&self, guild: &str, body: &Value) -> Result<Value> {
        let path = format!("/guilds/{guild}/roles");
        self.json(with_json(self.request(Method::POST, &path), body))
            .await
    }

    pub async fn modify_role(&self, guild: &str, role: &str, body: &Value) -> Result<Value> {
        let path = format!("/guilds/{guild}/roles/{role}");
        self.json(with_json(self.request(Method::PATCH, &path), body))
            .await
    }

    pub async fn move_roles(&self, guild: &str, positions: &Value) -> Result<Value> {
        let path = format!("/guilds/{guild}/roles");
        self.json(with_json(self.request(Method::PATCH, &path), positions))
            .await
    }

    pub async fn delete_role(&self, guild: &str, role: &str) -> Result<()> {
        let path = format!("/guilds/{guild}/roles/{role}");
        self.empty(self.request(Method::DELETE, &path)).await
    }

    pub async fn role_member_ids(&self, guild: &str, role: &str) -> Result<Value> {
        let path = format!("/guilds/{guild}/roles/{role}/member-ids");
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn add_role_members(
        &self,
        guild: &str,
        role: &str,
        members: &[String],
    ) -> Result<Value> {
        let path = format!("/guilds/{guild}/roles/{role}/members");
        let body = json!({ "member_ids": members });
        self.json(with_json(self.request(Method::PATCH, &path), &body))
            .await
    }

    pub async fn set_member_roles(&self, guild: &str, user: &str, roles: &[String]) -> Result<()> {
        let path = format!("/guilds/{guild}/members/{user}");
        let body = json!({ "roles": roles });
        self.empty(with_json(self.request(Method::PATCH, &path), &body))
            .await
    }

    pub async fn modify_me(&self, body: &Value) -> Result<Value> {
        self.json(with_json(self.request(Method::PATCH, "/users/@me"), body))
            .await
    }

    pub async fn modify_profile_me(&self, body: &Value) -> Result<Value> {
        self.json(with_json(
            self.request(Method::PATCH, "/users/@me/profile"),
            body,
        ))
        .await
    }

    pub async fn set_server_tag(&self, server: Option<&str>) -> Result<()> {
        let body = serde_json::json!({
            "identity_guild_id": server,
            "identity_enabled": server.is_some(),
        });
        self.empty(with_json(
            self.request(Method::PUT, "/users/@me/clan"),
            &body,
        ))
        .await
    }

    pub async fn modify_member_voice(&self, guild: &str, user: &str, body: &Value) -> Result<()> {
        let path = format!("/guilds/{guild}/members/{user}");
        self.empty(with_json(self.request(Method::PATCH, &path), body))
            .await
    }

    pub async fn member_role(&self, guild: &str, user: &str, role: &str, add: bool) -> Result<()> {
        let path = format!("/guilds/{guild}/members/{user}/roles/{role}");
        let method = if add { Method::PUT } else { Method::DELETE };
        self.empty(self.request(method, &path)).await
    }

    pub async fn time_out(
        &self,
        guild: &str,
        user: &str,
        until: Option<&str>,
        reason: &str,
    ) -> Result<()> {
        let path = format!("/guilds/{guild}/members/{user}");
        let body = json!({"communication_disabled_until": until});
        let request = with_json(self.request(Method::PATCH, &path), &body);
        self.empty(audit_reason(request, reason)).await
    }

    pub async fn kick(&self, guild: &str, user: &str, reason: &str) -> Result<()> {
        let path = format!("/guilds/{guild}/members/{user}");
        self.empty(audit_reason(self.request(Method::DELETE, &path), reason))
            .await
    }

    pub async fn ban(
        &self,
        guild: &str,
        user: &str,
        delete_seconds: u32,
        reason: &str,
    ) -> Result<()> {
        let path = format!("/guilds/{guild}/bans/{user}");
        let body = json!({"delete_message_seconds": delete_seconds.min(MAX_BAN_DELETE)});
        let request = with_json(self.request(Method::PUT, &path), &body);
        self.empty(audit_reason(request, reason)).await
    }

    pub async fn create_invite(
        &self,
        channel: &str,
        max_age: u32,
        max_uses: u32,
    ) -> Result<String> {
        let path = format!("/channels/{channel}/invites");
        let body = json!({"max_age": max_age, "max_uses": max_uses, "temporary": false});
        self.invite(with_json(self.request(Method::POST, &path), &body))
            .await
    }

    pub async fn create_invite_once(&self, channel: &str) -> Result<String> {
        let path = format!("/channels/{channel}/invites");
        let body = json!({"max_uses": 1, "unique": true});
        let request = with_json(self.request(Method::POST, &path), &body)
            .header("X-Context-Properties", context("User Invite Context Menu"));
        self.invite(request).await
    }

    async fn invite(&self, request: RequestBuilder) -> Result<String> {
        let response = self.execute(request).await?;
        if response.status() == StatusCode::NO_CONTENT {
            bail!("This server has paused invites.");
        }
        let invite: Value = serde_json::from_slice(
            &response
                .bytes()
                .await
                .context("could not read Discord's answer")?,
        )
        .context("could not understand Discord's answer")?;
        invite["code"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| anyhow!("Discord made no invite."))
    }

    pub async fn resolve_invite(&self, code: &str, typed: Option<&str>) -> Result<Value> {
        let mut path = format!(
            "/invites/{}?with_counts=true&with_expiration=true&with_permissions=true",
            encode(code)
        );
        if let Some(typed) = typed {
            let _ = write!(path, "&inputValue={}", encode(typed));
        }
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn scheduled_event(&self, guild: &str, event: &str) -> Result<Value> {
        let path = format!("/guilds/{guild}/scheduled-events/{event}?with_user_count=true");
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn create_scheduled_event(&self, guild: &str, body: &Value) -> Result<Value> {
        let path = format!("/guilds/{guild}/scheduled-events");
        self.json(with_json(self.request(Method::POST, &path), body))
            .await
    }

    pub async fn own_scheduled_events(&self, guild: &str) -> Result<Value> {
        let path = format!("/users/@me/scheduled-events?guild_ids={guild}");
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn set_scheduled_event_interest(
        &self,
        guild: &str,
        event: &str,
        interested: bool,
    ) -> Result<()> {
        let path = format!("/guilds/{guild}/scheduled-events/{event}/users/@me");
        let request = if interested {
            with_json(
                self.request(Method::PUT, &path),
                &json!({ "response": scheduled_event::INTERESTED }),
            )
        } else {
            self.request(Method::DELETE, &path)
        };
        self.empty(request).await
    }

    pub async fn gift_code(&self, code: &str) -> Result<Value> {
        let path = format!(
            "/entitlements/gift-codes/{}?with_application=false&with_subscription_plan=true",
            encode(code)
        );
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn redeem_gift_code(&self, code: &str, channel: Option<&str>) -> Result<Value> {
        let path = format!("/entitlements/gift-codes/{}/redeem", encode(code));
        let body = json!({"channel_id": channel, "gateway_checkout_context": null});
        self.json(with_json(self.request(Method::POST, &path), &body))
            .await
    }

    pub async fn oauth_preview(&self, query: &str) -> Result<Value> {
        let path = format!("/oauth2/authorize?{query}");
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn authorize_oauth(
        &self,
        query: &str,
        user_install: bool,
        guild: Option<&str>,
        permissions: Option<u64>,
    ) -> Result<Value> {
        let path = format!("/oauth2/authorize?{query}");
        let body = json!({
            "authorize": true,
            "integration_type": u64::from(user_install),
            "guild_id": guild,
            "permissions": permissions.map(|bits| bits.to_string()),
        });
        self.json(with_json(self.request(Method::POST, &path), &body))
            .await
    }

    pub async fn accept_invite(
        &self,
        code: &str,
        session: &str,
        context: &Value,
        solved: Option<(&Captcha, &str)>,
    ) -> Result<Value> {
        let path = format!("/invites/{}", encode(code));
        let body = json!({"session_id": session});
        let mut request = with_json(self.request(Method::POST, &path), &body)
            .header("X-Context-Properties", encoded_context(context));
        if let Some((captcha, solution)) = solved {
            for (name, value) in captcha.headers(solution) {
                request = request.header(name, value);
            }
        }
        self.json(request).await
    }

    pub async fn channel(&self, channel: &str) -> Result<Value> {
        let path = format!("/channels/{channel}");
        self.json(self.request(Method::GET, &path)).await
    }

    pub async fn create_channel(&self, guild: &str, body: &Value) -> Result<Value> {
        let path = format!("/guilds/{guild}/channels");
        self.json(with_json(self.request(Method::POST, &path), body))
            .await
    }

    pub async fn create_guild(&self, template: Option<&str>, body: &Value) -> Result<Value> {
        let path = match template {
            Some(code) => format!("/guilds/templates/{code}"),
            None => "/guilds".to_owned(),
        };
        self.json(with_json(self.request(Method::POST, &path), body))
            .await
    }

    pub async fn edit_channel(&self, channel: &str, body: &Value) -> Result<()> {
        let path = format!("/channels/{channel}");
        self.json(with_json(self.request(Method::PATCH, &path), body))
            .await
            .map(drop)
    }

    pub async fn move_channels(&self, guild: &str, moves: &Value) -> Result<()> {
        let path = format!("/guilds/{guild}/channels");
        self.empty(with_json(self.request(Method::PATCH, &path), moves))
            .await
    }

    pub async fn delete_channel(&self, channel: &str) -> Result<()> {
        let path = format!("/channels/{channel}");
        self.json(self.request(Method::DELETE, &path))
            .await
            .map(drop)
    }

    pub async fn put_overwrite(&self, channel: &str, id: &str, body: &Value) -> Result<()> {
        let path = format!("/channels/{channel}/permissions/{id}");
        self.empty(with_json(self.request(Method::PUT, &path), body))
            .await
    }

    pub async fn delete_overwrite(&self, channel: &str, id: &str) -> Result<()> {
        let path = format!("/channels/{channel}/permissions/{id}");
        self.empty(self.request(Method::DELETE, &path)).await
    }

    pub async fn leave_guild(&self, guild: &str) -> Result<()> {
        let path = format!("/users/@me/guilds/{guild}");
        self.empty(with_json(
            self.request(Method::DELETE, &path),
            &json!({"lurking": false}),
        ))
        .await
    }

    pub async fn ringable(&self, channel: &str) -> Result<bool> {
        let path = format!("/channels/{channel}/call");
        let answer = self.json(self.request(Method::GET, &path)).await?;
        Ok(answer["ringable"].as_bool().unwrap_or(false))
    }

    pub async fn ring(&self, channel: &str) -> Result<()> {
        let path = format!("/channels/{channel}/call/ring");
        let body = json!({"recipients": null});
        self.empty(with_json(self.request(Method::POST, &path), &body))
            .await
    }

    pub async fn stop_ringing(&self, channel: &str, me: &str) -> Result<()> {
        let path = format!("/channels/{channel}/call/stop-ringing");
        let body = json!({"recipients": [me]});
        self.empty(with_json(self.request(Method::POST, &path), &body))
            .await
    }

    pub async fn stream_preview(&self, stream_key: &str, thumbnail: &str) -> Result<()> {
        let path = format!("/streams/{stream_key}/preview");
        let body = json!({"thumbnail": thumbnail});
        self.empty(with_json(self.request(Method::POST, &path), &body))
            .await
    }

    pub async fn default_soundboard_sounds(&self) -> Result<Vec<crate::soundboard::Sound>> {
        let sounds = self
            .json(self.request(Method::GET, "/soundboard-default-sounds"))
            .await?;
        Ok(crate::soundboard::parse_all(&sounds))
    }

    pub async fn send_soundboard_sound(
        &self,
        channel: &str,
        sound: &crate::soundboard::Sound,
    ) -> Result<()> {
        let path = format!("/channels/{channel}/send-soundboard-sound");
        let mut body = json!({
            "sound_id": sound.id,
            "emoji_id": sound.emoji_id,
            "emoji_name": sound.emoji_name,
        });
        if let Some(guild) = &sound.guild {
            body["source_guild_id"] = json!(guild);
        }
        self.empty(with_json(self.request(Method::POST, &path), &body))
            .await
    }

    pub async fn custom_call_sound(&self, channel: &str, animation: u32) -> Result<()> {
        let path = format!("/channels/{channel}/custom-call-sounds");
        let body = json!({"animation_type": 0, "animation_id": animation});
        self.empty(with_json(self.request(Method::POST, &path), &body))
            .await
    }

    pub async fn download(&self, url: &str, limit: usize) -> Result<Vec<u8>> {
        allowed(url)?;
        let _turn = self.downloads.acquire().await?;
        self.read_file(url, limit).await
    }

    pub async fn download_head(&self, url: &str, last_byte: u64) -> Result<FileHead> {
        allowed(url)?;
        let _turn = self.downloads.acquire().await?;
        self.read_head(url, last_byte).await
    }

    async fn read_head(&self, url: &str, last_byte: u64) -> Result<FileHead> {
        self.hosts.ready(&self.http, url).await;
        let request = self
            .http
            .get(url)
            .header(reqwest::header::RANGE, format!("bytes=0-{last_byte}"))
            .header(reqwest::header::ACCEPT, "text/plain");
        let mut response = self.send_file(request).await?;
        let header = |name| response.headers().get(name)?.to_str().ok();
        let content_type = header(reqwest::header::CONTENT_TYPE).map(str::to_owned);
        let total = header(reqwest::header::CONTENT_RANGE)
            .and_then(|range| range.rsplit('/').next()?.parse::<u64>().ok());
        let mut bytes = Vec::new();
        while let Some(chunk) = self.next_chunk(&mut response).await? {
            bytes.extend_from_slice(&chunk);
            if bytes.len() as u64 > last_byte {
                break;
            }
        }
        bytes.truncate(usize::try_from(last_byte + 1)?);
        let left = total.map_or(0, |total| total.saturating_sub(bytes.len() as u64));
        Ok(FileHead {
            bytes,
            left,
            content_type,
        })
    }

    pub async fn download_now(&self, url: &str, limit: usize) -> Result<Vec<u8>> {
        allowed(url)?;
        self.read_file(url, limit).await
    }

    async fn read_file(&self, url: &str, limit: usize) -> Result<Vec<u8>> {
        let mut response = self.get_file(url).await?;
        let mut data = Vec::new();
        while let Some(chunk) = self.next_chunk(&mut response).await? {
            data.extend_from_slice(&chunk);
            if data.len() > limit {
                bail!("the file is too large");
            }
        }
        Ok(data)
    }

    pub async fn download_into(
        &self,
        url: &str,
        file: &mut std::fs::File,
        limit: u64,
    ) -> Result<u64> {
        use std::io::Write;
        allowed(url)?;
        let mut response = self.get_file(url).await?;
        if response.content_length().is_some_and(|size| size > limit) {
            return Err(TooLarge.into());
        }
        let mut size = 0;
        while let Some(chunk) = self.next_chunk(&mut response).await? {
            size += chunk.len() as u64;
            if size > limit {
                return Err(TooLarge.into());
            }
            file.write_all(&chunk).context("could not keep the file")?;
        }
        file.flush().context("could not keep the file")?;
        Ok(size)
    }

    pub async fn download_part(
        &self,
        url: &str,
        from: u64,
        to: Option<u64>,
        limit: u64,
    ) -> Result<
        FilePart<
            impl futures_util::Stream<Item = Result<impl std::ops::Deref<Target = [u8]> + Send + use<>>>
            + Send
            + Unpin
            + use<>,
        >,
    > {
        allowed(url)?;
        let range = match to {
            Some(to) => format!("bytes={from}-{}", to.saturating_sub(1)),
            None => format!("bytes={from}-"),
        };
        self.hosts.ready(&self.http, url).await;
        let response = self
            .send_file(self.http.get(url).header(header::RANGE, range))
            .await?;
        let (start, size) = if response.status() == StatusCode::PARTIAL_CONTENT {
            response
                .headers()
                .get(header::CONTENT_RANGE)
                .and_then(|value| content_range(value.to_str().ok()?))
                .context("Discord sent part of the file without saying which")?
        } else {
            (0, response.content_length())
        };
        if size.is_some_and(|size| size > limit) {
            return Err(TooLarge.into());
        }
        let stall = self.stall;
        let chunks =
            futures_util::stream::unfold(Some((response, start)), move |state| async move {
                let (mut response, at) = state?;
                match tokio::time::timeout(stall, response.chunk()).await {
                    Err(_) => Some((Err(Stalled.into()), None)),
                    Ok(Err(error)) => Some((
                        Err(anyhow::Error::new(error).context("the download stopped")),
                        None,
                    )),
                    Ok(Ok(None)) => None,
                    Ok(Ok(Some(chunk))) => {
                        let at = at + chunk.len() as u64;
                        if at > limit {
                            return Some((Err(TooLarge.into()), None));
                        }
                        Some((Ok(chunk), Some((response, at))))
                    }
                }
            });
        Ok(FilePart {
            start,
            size,
            chunks: Box::pin(chunks),
        })
    }

    async fn get_file(&self, url: &str) -> Result<Response> {
        self.hosts.ready(&self.http, url).await;
        self.send_file(self.http.get(url)).await
    }

    async fn send_file(&self, request: RequestBuilder) -> Result<Response> {
        let response = tokio::time::timeout(self.stall, request.send())
            .await
            .map_err(|_| Stalled)?
            .context("could not reach Discord")?;
        if !response.status().is_success() {
            return Err(Refused(response.status()).into());
        }
        Ok(response)
    }

    async fn next_chunk(
        &self,
        response: &mut Response,
    ) -> Result<Option<impl std::ops::Deref<Target = [u8]>>> {
        tokio::time::timeout(self.stall, response.chunk())
            .await
            .map_err(|_| Stalled)?
            .context("the download stopped")
    }

    pub(crate) async fn json(&self, request: RequestBuilder) -> Result<Value> {
        let response = self.execute(request).await?;
        let body = response
            .bytes()
            .await
            .context("could not read Discord's answer")?;
        serde_json::from_slice(&body).context("could not understand Discord's answer")
    }

    async fn empty(&self, request: RequestBuilder) -> Result<()> {
        self.execute(request).await.map(drop)
    }

    async fn execute(&self, request: RequestBuilder) -> Result<Response> {
        self.send_request(request, true).await
    }

    async fn send_request(&self, request: RequestBuilder, again: bool) -> Result<Response> {
        let (client, request) = request.build_split();
        let mut request = request.context("could not build the request")?;
        let route = limits::route(request.method(), request.url().path());
        let mut retried = !again;
        loop {
            match self.refusals.check() {
                Ok(()) => {}
                Err(Stopped::Unauthorized) => bail!(UNAUTHORIZED),
                Err(Stopped::Refused(wait)) => bail!(
                    "Discord refused too many of SelixyYap's requests lately, so SelixyYap stopped asking. Try again in {} min.",
                    wait.as_secs().div_ceil(60)
                ),
            }
            if let Err(wait) = self.limits.acquire(&route).await {
                bail!(
                    "Discord asks SelixyYap to slow down. Try again in {} s.",
                    wait.as_secs()
                );
            }
            let again = if retried { None } else { request.try_clone() };
            let response = client
                .execute(request)
                .await
                .context("Can't reach Discord.")?;
            let status = response.status();
            let linked = !self.token().is_empty();
            if linked {
                self.refusals.answered(status);
            }
            if status == StatusCode::UNAUTHORIZED && linked {
                let body = body(response).await;
                if body["code"] == 0 {
                    tracing::warn!("Discord refused the login; SelixyYap stops asking");
                    self.refusals.unauthorized();
                }
                return Err(refusal(status, &body));
            }
            if status != StatusCode::TOO_MANY_REQUESTS {
                self.limits.update(&route, response.headers());
                return checked(response).await;
            }
            let headers = response.headers().clone();
            let body = body(response).await;
            self.limits.limited(&route, &headers, &body);
            let Some(next) = again else {
                return Err(refusal(status, &body));
            };
            tracing::warn!(
                route,
                "Discord limited a request; sending it again after the wait"
            );
            request = next;
            retried = true;
        }
    }
}

pub(crate) enum GameList {
    Unchanged,
    Written(Option<String>),
}

async fn checked(response: Response) -> Result<Response> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    Err(refusal(status, &body(response).await))
}

async fn body(response: Response) -> Value {
    match response.bytes().await {
        Ok(body) => serde_json::from_slice(&body).unwrap_or_default(),
        Err(_) => Value::Null,
    }
}

fn refusal(status: StatusCode, body: &Value) -> anyhow::Error {
    let detail = anyhow::Error::new(Refused(status));
    let detail = match (body["code"].as_u64(), body["message"].as_str()) {
        (Some(code), Some(message)) => detail.context(DiscordError {
            code,
            message: message.to_owned(),
            field_message: first_field_message(&body["errors"]),
        }),
        _ => detail,
    };
    if status == StatusCode::UNAUTHORIZED
        && body["code"] == mfa::MFA_REQUIRED
        && let Some(required) = mfa::Required::from_body(body)
    {
        return detail.context(required);
    }
    detail.context(match (status, body["code"].as_u64()) {
        (_, Some(UNKNOWN_USERNAME)) => anyhow!("Discord has nobody by that username."),
        (_, Some(REQUESTS_CLOSED)) => {
            anyhow!("They don't take friend requests from people they don't know.")
        }
        (_, Some(ALREADY_FRIENDS)) => anyhow!("You're already friends."),
        (_, Some(UNKNOWN_APPLICATION)) => anyhow!("Discord doesn't know that application."),
        (_, Some(UNKNOWN_INVITE | INVALID_INVITE)) => {
            anyhow!("This invite is invalid or has expired.")
        }
        (StatusCode::NOT_FOUND, Some(INVALID_REMOTE_AUTH_TICKET)) => {
            anyhow!("Discord rejected the QR sign-in ticket. Try again with a new code.")
        }
        (_, Some(BANNED)) => anyhow!("You're banned from this server."),
        (_, Some(TOO_MANY_SERVERS)) => {
            anyhow!("You're in as many servers as Discord allows. Leave one to join another.")
        }
        (_, Some(SERVER_FULL)) => anyhow!("This server is full."),
        (_, Some(INVITES_PAUSED)) => anyhow!("This server has paused invites."),
        (_, Some(UNKNOWN_GIFT)) => anyhow!("This gift code is invalid or has expired."),
        (_, Some(GIFT_EXHAUSTED)) => anyhow!("This gift has already been redeemed."),
        (_, Some(GIFT_OWNED)) => anyhow!("You already have what this gift grants."),
        (_, Some(GIFT_SELF)) => anyhow!("You can't redeem a gift you made."),
        (_, Some(GIFT_SUBSCRIPTION_MANAGED)) => anyhow!(
            "You subscribe to Nitro through another provider, such as an app store, so you can't redeem Nitro gifts."
        ),
        (_, Some(GIFT_SUBSCRIPTION_INCOMPATIBLE)) => {
            anyhow!("You can't redeem this gift while you're subscribed to Nitro.")
        }
        (_, Some(GIFT_INVOICE_OPEN)) => {
            anyhow!("You can't redeem this gift while your subscription has an open invoice.")
        }
        (_, Some(GIFT_FRAUD_REJECTED)) => anyhow!("Discord won't let this account use this gift."),
        (_, Some(UNKNOWN_EVENT)) => anyhow!("This event doesn't exist."),
        (_, Some(mfa::INVALID_MFA)) => anyhow!("That didn't work. Check it and try again."),
        (_, Some(mfa::MFA_REQUIRED)) => {
            anyhow!("Discord asks for two-factor authentication, which SelixyYap can't do here.")
        }
        (_, Some(MISSING_PERMISSIONS)) => {
            anyhow!("You don't have permission to do that in this server.")
        }
        (StatusCode::BAD_REQUEST, Some(INVALID_FORM_BODY)) if form_errors(body).is_some() => {
            anyhow!(form_errors(body).unwrap_or_default())
        }
        (StatusCode::UNAUTHORIZED, Some(code)) if code != 0 => match body["message"].as_str() {
            Some(message) => anyhow!("Discord refused: {message}"),
            None => anyhow!("Discord answered {status}."),
        },
        _ => match status {
            StatusCode::UNAUTHORIZED => anyhow!(UNAUTHORIZED),
            StatusCode::FORBIDDEN => {
                anyhow!("Discord says you don't have permission to do that here.")
            }
            StatusCode::NOT_FOUND => anyhow!("Discord no longer has that message or channel."),
            StatusCode::PAYLOAD_TOO_LARGE => {
                anyhow!("Discord says the file is too large for your account.")
            }
            StatusCode::TOO_MANY_REQUESTS => {
                let wait = body["retry_after"].as_f64().unwrap_or(1.0).ceil();
                anyhow!("Discord asks SelixyYap to slow down. Try again in {wait} s.")
            }
            StatusCode::BAD_REQUEST if body["captcha_key"].is_array() => {
                let message = "Discord asked for a captcha. Do this in the Discord app for now.";
                return match Captcha::from_body(body) {
                    Some(captcha) => anyhow::Error::new(captcha).context(message),
                    None => anyhow!(message),
                };
            }
            _ => match body["message"].as_str() {
                Some(message) => anyhow!("Discord refused: {message}"),
                None => anyhow!("Discord answered {status}."),
            },
        },
    })
}

fn first_field_message(errors: &Value) -> Option<String> {
    match errors.get("_errors") {
        Some(found) => found[0]["message"].as_str().map(str::to_owned),
        None => first_field_message(errors.as_object()?.values().next()?),
    }
}

fn form_errors(body: &Value) -> Option<String> {
    fn walk(value: &Value, field: &str, found: &mut Vec<String>) {
        let Some(object) = value.as_object() else {
            return;
        };
        if let Some(errors) = object.get("_errors").and_then(Value::as_array) {
            for error in errors {
                if let Some(message) = error["message"].as_str() {
                    found.push(match field {
                        "" => message.to_owned(),
                        field => format!("{field}: {message}"),
                    });
                }
            }
        }
        for (key, value) in object.iter().filter(|(key, _)| *key != "_errors") {
            let field = if key.bytes().all(|byte| byte.is_ascii_digit()) {
                field.to_owned()
            } else {
                let mut words = key.replace('_', " ");
                if let Some(first) = words.get_mut(..1) {
                    first.make_ascii_uppercase();
                }
                words
            };
            walk(value, &field, found);
        }
    }
    let mut found = Vec::new();
    walk(&body["errors"], "", &mut found);
    (!found.is_empty()).then(|| found.join(" "))
}

const REQUESTS_CLOSED: u64 = 80000;
const UNKNOWN_USERNAME: u64 = 80004;
const ALREADY_FRIENDS: u64 = 80007;
const UNKNOWN_APPLICATION: u64 = 10002;
const UNKNOWN_INVITE: u64 = 10006;
const INVALID_INVITE: u64 = 50020;
const INVALID_REMOTE_AUTH_TICKET: u64 = 20042;
const BANNED: u64 = 40007;
const TOO_MANY_SERVERS: u64 = 30001;
const SERVER_FULL: u64 = 30019;
const UNKNOWN_GIFT: u64 = 10038;
const GIFT_EXHAUSTED: u64 = 50050;
const GIFT_OWNED: u64 = 50051;
const GIFT_SELF: u64 = 50054;
const GIFT_FRAUD_REJECTED: u64 = 50097;
const GIFT_SUBSCRIPTION_MANAGED: u64 = 100021;
const GIFT_SUBSCRIPTION_INCOMPATIBLE: u64 = 100023;
const GIFT_INVOICE_OPEN: u64 = 100024;
const INVITES_PAUSED: u64 = 40069;
const UNKNOWN_EVENT: u64 = 10070;
const MISSING_PERMISSIONS: u64 = 50013;
const INVALID_FORM_BODY: u64 = 50035;

fn context(place: &str) -> String {
    encoded_context(&json!({"location": place}))
}

fn encoded_context(context: &Value) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(context.to_string())
}

fn message_body(content: &str, nonce: &str) -> Value {
    json!({
        "mobile_network_type": "unknown",
        "content": content,
        "nonce": nonce,
        "tts": false,
        "flags": 0,
    })
}

fn attachments(uploads: &[Upload]) -> Value {
    uploads
        .iter()
        .enumerate()
        .map(|(index, upload)| {
            json!({
                "id": index.to_string(),
                "filename": upload.filename,
                "uploaded_filename": upload.uploaded_filename,
            })
        })
        .collect()
}

fn post_body(
    title: &str,
    archive_after: u16,
    tags: &[String],
    content: &str,
    uploads: &[Upload],
) -> Value {
    let mut message = json!({ "content": content });
    if !uploads.is_empty() {
        message["attachments"] = attachments(uploads);
    }
    json!({
        "name": title,
        "auto_archive_duration": archive_after,
        "applied_tags": tags,
        "message": message,
    })
}

fn form(fields: &[(&str, &str)], file: (&str, &str, &[u8])) -> (String, Vec<u8>) {
    let boundary = format!("selixyyap{:016x}", rand::random::<u64>());
    let mut body = Vec::with_capacity(file.2.len() + 512);
    for (name, value) in fields {
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
            )
            .as_bytes(),
        );
    }
    let (filename, mime, data) = file;
    let filename = filename.replace(['"', '\r', '\n'], "_");
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: {mime}\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(data);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

pub(crate) fn with_json(request: RequestBuilder, body: &Value) -> RequestBuilder {
    request
        .header(header::CONTENT_TYPE, "application/json")
        .body(body.to_string())
}

pub const MAX_BAN_DELETE: u32 = 7 * 24 * 3600;

const MAX_REASON: usize = 512;

fn audit_reason(request: RequestBuilder, reason: &str) -> RequestBuilder {
    let reason = reason.trim();
    if reason.is_empty() {
        return request;
    }
    let end = reason
        .char_indices()
        .nth(MAX_REASON)
        .map_or(reason.len(), |(end, _)| end);
    request.header("X-Audit-Log-Reason", encode(&reason[..end]))
}

fn encode(segment: &str) -> String {
    let mut encoded = String::with_capacity(segment.len() * 3);
    for byte in segment.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            encoded.push(byte as char);
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

fn allowed(url: &str) -> Result<()> {
    let test_file = client::test_server()
        .and_then(|server| url.strip_prefix(server))
        .is_some_and(|path| path.starts_with('/'));
    if !discord_file(url)
        && !test_file
        && !crate::gifs::provider_media(url)
        && !crate::activity::outside_picture(url)
    {
        bail!("not a Discord file");
    }
    Ok(())
}

fn discord_file(url: &str) -> bool {
    let Some(host) = url
        .strip_prefix("https://")
        .and_then(|rest| rest.split_once('/'))
        .map(|(host, _)| host)
    else {
        return false;
    };
    let proxy = host
        .strip_prefix("images-ext-")
        .and_then(|host| host.strip_suffix(".discordapp.net"))
        .is_some_and(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()));
    proxy || host == "cdn.discordapp.com" || host == "media.discordapp.net"
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_poll_goes_as_discords_client_sends_it() {
        use super::{NewAnswer, NewPoll};
        let answer = |text: &str, emoji: Option<&str>| NewAnswer {
            text: text.into(),
            emoji: emoji.map(Into::into),
        };
        let poll = NewPoll {
            question: "Lunch?".into(),
            answers: vec![
                answer("Pizza", Some("🍕")),
                answer("Soup", Some("talk:77")),
                answer("Salad", None),
            ],
            hours: 24,
            multiselect: true,
        };
        assert_eq!(
            poll.body(),
            serde_json::json!({
                "question": {"text": "Lunch?"},
                "answers": [
                    {"poll_media": {"text": "Pizza", "emoji": {"name": "🍕"}}},
                    {"poll_media": {"text": "Soup", "emoji": {"id": "77", "name": ""}}},
                    {"poll_media": {"text": "Salad"}},
                ],
                "allow_multiselect": true,
                "duration": 24,
                "layout_type": 1,
            })
        );
    }

    #[test]
    fn a_forum_post_nests_its_first_message() {
        let upload = super::Upload {
            filename: "crash.png".into(),
            uploaded_filename: "uploads/1/crash.png".into(),
        };
        assert_eq!(
            super::post_body("Crash", 4320, &["7".into()], "It closes.", &[upload]),
            serde_json::json!({
                "name": "Crash",
                "auto_archive_duration": 4320,
                "applied_tags": ["7"],
                "message": {
                    "content": "It closes.",
                    "attachments": [
                        { "id": "0", "filename": "crash.png", "uploaded_filename": "uploads/1/crash.png" },
                    ],
                },
            })
        );
    }

    #[test]
    fn downloads_that_may_work_later() {
        use super::{Refused, StatusCode, may_work_later};
        let refused = |status| anyhow::Error::from(Refused(status));
        assert!(may_work_later(&refused(StatusCode::SERVICE_UNAVAILABLE)));
        assert!(may_work_later(&refused(StatusCode::TOO_MANY_REQUESTS)));
        assert!(!may_work_later(&refused(StatusCode::NOT_FOUND)));
        assert!(!may_work_later(&refused(StatusCode::FORBIDDEN)));
        assert!(!may_work_later(&anyhow::anyhow!("the file is too large")));
    }

    #[test]
    fn upload_limits_follow_nitro_and_boosts() {
        use super::{MIB, upload_limit};
        assert_eq!(upload_limit(0, None), 20 * MIB, "without Nitro");
        assert_eq!(upload_limit(3, None), 50 * MIB, "Nitro Basic");
        assert_eq!(upload_limit(2, None), 500 * MIB, "Nitro");
        assert_eq!(upload_limit(0, Some(1)), 20 * MIB, "level 1 adds nothing");
        assert_eq!(upload_limit(0, Some(2)), 50 * MIB);
        assert_eq!(upload_limit(0, Some(3)), 100 * MIB);
        assert_eq!(upload_limit(2, Some(3)), 500 * MIB, "the larger wins");
    }

    #[test]
    fn says_where_actions_happen_as_discords_client_does() {
        assert_eq!(
            super::context("User Profile"),
            "eyJsb2NhdGlvbiI6IlVzZXIgUHJvZmlsZSJ9"
        );
        assert_eq!(
            super::context("Friends"),
            "eyJsb2NhdGlvbiI6IkZyaWVuZHMifQ=="
        );
    }

    #[test]
    fn encodes_emoji_for_paths() {
        assert_eq!(super::encode("👍"), "%F0%9F%91%8D");
        assert_eq!(super::encode("pog:5"), "pog%3A5");
    }

    #[tokio::test]
    async fn a_download_discord_stops_sending_gives_up() {
        use tokio::{
            io::{AsyncReadExt, AsyncWriteExt},
            net::TcpListener,
        };
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let mut held = vec![];
            for answer in [
                &b"HTTP/1.1 200 OK\r\ncontent-length: 8\r\n\r\nhalf"[..],
                b"",
            ] {
                let (mut socket, _) = listener.accept().await.unwrap();
                let _ = socket.read(&mut [0; 1024]).await;
                socket.write_all(answer).await.unwrap();
                held.push(socket);
            }
            std::future::pending::<()>().await;
        });
        let mut api = super::Api::anonymous().unwrap();
        api.stall = std::time::Duration::from_millis(200);
        let url = format!("http://{address}/a.png");
        for _ in 0..2 {
            let error = api.read_file(&url, 1 << 10).await.unwrap_err();
            assert!(error.is::<super::Stalled>(), "{error:#}");
            assert!(super::may_work_later(&error));
        }
    }

    #[tokio::test]
    async fn the_head_of_a_file_asks_a_range_and_counts_what_is_left() {
        use tokio::{
            io::{AsyncReadExt, AsyncWriteExt},
            net::TcpListener,
        };
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let requests = tokio::spawn(async move {
            let mut requests = vec![];
            for answer in [
                &b"HTTP/1.1 206 Partial Content\r\ncontent-type: text/plain; charset=utf-16\r\n\
                   content-range: bytes 0-3/10\r\ncontent-length: 4\r\nconnection: close\r\n\r\nhead"
                    [..],
                b"HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\nconnection: close\r\n\r\n",
            ] {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut read = [0; 1024];
                let got = socket.read(&mut read).await.unwrap();
                requests.push(String::from_utf8_lossy(&read[..got]).to_lowercase());
                socket.write_all(answer).await.unwrap();
            }
            requests
        });
        let api = super::Api::anonymous().unwrap();
        let url = format!("http://{address}/a.txt");
        let head = api.read_head(&url, 3).await.unwrap();
        assert_eq!((head.bytes.as_slice(), head.left), (&b"head"[..], 6));
        assert_eq!(
            head.content_type.as_deref(),
            Some("text/plain; charset=utf-16")
        );
        assert!(api.read_head(&url, 3).await.is_err());
        assert!(requests.await.unwrap()[0].contains("range: bytes=0-3\r\n"));
    }

    #[tokio::test]
    async fn a_vote_puts_its_answers_and_keeps_why_discord_refused() {
        use tokio::{
            io::{AsyncReadExt, AsyncWriteExt},
            net::TcpListener,
        };
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let asked = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut read = String::new();
            while !read.ends_with('}') {
                let mut chunk = [0; 4096];
                let got = socket.read(&mut chunk).await.unwrap();
                read.push_str(&String::from_utf8_lossy(&chunk[..got]));
            }
            let body = r#"{"code": 520001, "message": "Poll has expired"}"#;
            let answer = format!(
                "HTTP/1.1 400 Bad Request\r\ncontent-length: {}\r\n\
                 connection: close\r\n\r\n{body}",
                body.len()
            );
            socket.write_all(answer.as_bytes()).await.unwrap();
            read
        });
        let mut api = super::Api::anonymous().unwrap();
        api.base = format!("http://{address}/api/v9");
        let error = api.vote("11", "5", &[2]).await.unwrap_err();
        let refusal = error.downcast_ref::<super::DiscordError>().unwrap();
        assert_eq!(refusal.message, "Poll has expired");
        let asked = asked.await.unwrap();
        assert!(asked.starts_with("PUT /api/v9/channels/11/polls/5/answers/@me "));
        assert!(asked.ends_with(r#"{"answer_ids":[2]}"#));
    }

    #[tokio::test]
    async fn a_server_tag_goes_to_its_own_endpoint() {
        use tokio::{
            io::{AsyncReadExt, AsyncWriteExt},
            net::TcpListener,
        };
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let requests = tokio::spawn(async move {
            let mut requests = vec![];
            for _ in 0..2 {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut read = vec![];
                let (head, body) = loop {
                    let mut chunk = [0; 4096];
                    let got = socket.read(&mut chunk).await.unwrap();
                    read.extend_from_slice(&chunk[..got]);
                    let text = String::from_utf8_lossy(&read).into_owned();
                    let Some((head, body)) = text.split_once("\r\n\r\n") else {
                        continue;
                    };
                    let length = head
                        .lines()
                        .find_map(|line| {
                            line.to_lowercase()
                                .strip_prefix("content-length: ")?
                                .parse::<usize>()
                                .ok()
                        })
                        .unwrap_or_default();
                    if body.len() >= length {
                        break (head.to_owned(), body.to_owned());
                    }
                };
                socket
                    .write_all(b"HTTP/1.1 204 No Content\r\nconnection: close\r\n\r\n")
                    .await
                    .unwrap();
                let line = head.lines().next().unwrap().to_owned();
                let body: serde_json::Value = serde_json::from_str(&body).unwrap();
                requests.push((line, body));
            }
            requests
        });
        let mut api = super::Api::anonymous().unwrap();
        api.base = format!("http://{address}/api/v9");
        api.set_server_tag(Some("9")).await.unwrap();
        api.set_server_tag(None).await.unwrap();
        let line = "PUT /api/v9/users/@me/clan HTTP/1.1".to_owned();
        assert_eq!(
            requests.await.unwrap(),
            [
                (
                    line.clone(),
                    serde_json::json!({"identity_guild_id": "9", "identity_enabled": true})
                ),
                (
                    line,
                    serde_json::json!({"identity_guild_id": null, "identity_enabled": false})
                ),
            ]
        );
    }

    #[test]
    fn downloads_only_from_discord() {
        assert!(super::discord_file(
            "https://cdn.discordapp.com/attachments/1/2/a.png"
        ));
        assert!(super::discord_file(
            "https://images-ext-2.discordapp.net/external/x/https/example.com/a.png"
        ));
        assert!(!super::discord_file(
            "https://images-ext-.discordapp.net/a.png"
        ));
        assert!(!super::discord_file("https://example.com/a.png"));
        assert!(!super::discord_file(
            "https://cdn.discordapp.com.example.com/a.png"
        ));
    }

    #[test]
    fn refusals_carry_discords_code_and_say_what_went_wrong() {
        use super::{StatusCode, code, mfa, refusal};
        use serde_json::json;
        let form = json!({"code": 50035, "message": "Invalid Form Body", "errors": {
            "name": {"_errors": [{"code": "BASE_TYPE_BAD_LENGTH", "message": "Must be between 2 and 100 in length."}]},
            "traits": {"0": {"label": {"_errors": [{"message": "Too long."}]}}},
        }});
        let error = refusal(StatusCode::BAD_REQUEST, &form);
        assert_eq!(code(&error), Some(50035));
        assert_eq!(
            error.to_string(),
            "Name: Must be between 2 and 100 in length. Label: Too long."
        );

        let denied = json!({"code": 50013, "message": "Missing Permissions"});
        let error = refusal(StatusCode::FORBIDDEN, &denied);
        assert_eq!(
            error.to_string(),
            "You don't have permission to do that in this server."
        );

        let held = json!({"code": 60003, "message": "Two factor is required for this operation",
            "mfa": {"ticket": "t", "methods": [{"type": "totp"}]}});
        let error = refusal(StatusCode::UNAUTHORIZED, &held);
        let required = error.downcast_ref::<mfa::Required>().unwrap();
        assert_eq!(required.methods, [mfa::Method::Totp]);
        assert_eq!(code(&error), Some(60003));

        let other = json!({"code": 50001, "message": "Missing Access"});
        assert_eq!(
            refusal(StatusCode::UNAUTHORIZED, &other).to_string(),
            "Discord refused: Missing Access"
        );
        let login = json!({"code": 0, "message": "401: Unauthorized"});
        assert_eq!(
            refusal(StatusCode::UNAUTHORIZED, &login).to_string(),
            super::UNAUTHORIZED
        );
    }

    #[test]
    fn a_429_is_a_rate_limit_and_other_refusals_are_not() {
        use super::{Refused, StatusCode};
        assert!(Refused(StatusCode::TOO_MANY_REQUESTS).rate_limited());
        assert!(!Refused(StatusCode::NOT_FOUND).rate_limited());
        assert!(!Refused(StatusCode::FORBIDDEN).rate_limited());
        assert!(Refused(StatusCode::NOT_FOUND).gone());
        assert!(!Refused(StatusCode::TOO_MANY_REQUESTS).gone());
    }
}
