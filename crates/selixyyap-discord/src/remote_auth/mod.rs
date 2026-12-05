use std::{fmt, time::Duration};

use tokio::time::Interval;

use anyhow::{Context, Result, bail};
use futures_util::{SinkExt, StreamExt};
use rsa::{RsaPrivateKey, pkcs8::EncodePublicKey, rand_core::OsRng};
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::{
    Message,
    client::IntoClientRequest,
    http::{HeaderValue, header},
};

mod reply;
#[cfg(test)]
mod tests;

use self::reply::{Reply, login, reply};
use crate::{
    api::Api,
    captcha::{self, Captcha},
    client, websocket,
};

type Socket =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

const URL: &str = "wss://remote-auth-gateway.discord.gg/?v=2";
const KEY_BITS: usize = 2048;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Code(String),
    Scanned { name: String, avatar: String },
    Captcha(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stopped {
    Expired,
    Cancelled,
}

impl fmt::Display for Stopped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Stopped::Expired => "The code expired.",
            Stopped::Cancelled => "Linking was cancelled on the phone.",
        })
    }
}

impl std::error::Error for Stopped {}

pub async fn link(mut step: impl FnMut(Step)) -> Result<String> {
    Api::anonymous()?.learn_build_number().await;
    let key = tokio::task::spawn_blocking(|| RsaPrivateKey::new(&mut OsRng, KEY_BITS))
        .await?
        .context("could not make a key to link with")?;
    let public = key
        .to_public_key()
        .to_public_key_der()
        .context("could not encode the key to link with")?;
    let url = match client::test_server() {
        Some(server) => {
            let server = server
                .replacen("https://", "wss://", 1)
                .replacen("http://", "ws://", 1);
            format!("{server}/remote-auth/?v=2")
        }
        None => URL.to_owned(),
    };
    let mut request = url.into_client_request()?;
    let headers = request.headers_mut();
    headers.insert(
        header::USER_AGENT,
        HeaderValue::from_static(client::user_agent()),
    );
    headers.insert(
        header::ORIGIN,
        HeaderValue::from_static("https://discord.com"),
    );
    let (mut socket, _) = websocket::connect(request)
        .await
        .context("Can't reach Discord's login service.")?;
    let mut heartbeat = tokio::time::interval(Duration::from_secs(40));
    heartbeat.tick().await;
    loop {
        let message = tokio::select! {
            _ = heartbeat.tick() => {
                socket.send(text(json!({"op": "heartbeat"}))).await?;
                continue;
            }
            message = socket.next() => message,
        };
        let message = match message {
            Some(Ok(Message::Text(message))) => message,
            Some(Ok(Message::Close(_))) | None => return Err(Stopped::Expired.into()),
            Some(Ok(_)) => continue,
            Some(Err(error)) => {
                tracing::debug!(%error, "Discord's login service dropped the connection");
                return Err(Stopped::Expired.into());
            }
        };
        let message: Value = serde_json::from_str(&message)
            .context("could not understand Discord's login service")?;
        match reply(&key, public.as_bytes(), &message)? {
            Reply::Hello(interval, init) => {
                if let Some(interval) = interval {
                    heartbeat =
                        tokio::time::interval_at(tokio::time::Instant::now() + interval, interval);
                }
                socket.send(text(init)).await?;
            }
            Reply::Send(answer) => socket.send(text(answer)).await?,
            Reply::Show(shown) => step(shown),
            Reply::Trade(ticket) => {
                let encrypted = trade(&ticket, &mut socket, &mut heartbeat, &mut step).await?;
                let _ = socket.close(None).await;
                return login(&key, &Value::String(encrypted));
            }
            Reply::Login(token) => {
                let _ = socket.close(None).await;
                return Ok(token);
            }
            Reply::Cancelled => return Err(Stopped::Cancelled.into()),
            Reply::Nothing => {}
        }
    }
}

async fn trade(
    ticket: &str,
    socket: &mut Socket,
    heartbeat: &mut Interval,
    step: &mut impl FnMut(Step),
) -> Result<String> {
    let api = Api::anonymous()?;
    let mut solved: Option<(Captcha, String)> = None;
    for shown in 0..=captcha::TRIES {
        let solution = solved
            .as_ref()
            .map(|(captcha, solution)| (captcha, solution.as_str()));
        let error = match api.remote_auth_login(ticket, solution).await {
            Ok(encrypted) => return Ok(encrypted),
            Err(error) => error,
        };
        let Some(captcha) = error.downcast_ref::<Captcha>().cloned() else {
            return Err(error);
        };
        if shown == captcha::TRIES {
            bail!("Discord didn't take the captcha. Try again.");
        }
        let page = captcha::Page::serve(&captcha).await?;
        step(Step::Captcha(page.url.clone()));
        let solution = page.solution();
        tokio::pin!(solution);
        let mut open = true;
        let solution = loop {
            tokio::select! {
                solution = &mut solution => break solution?,
                _ = heartbeat.tick(), if open => {
                    open = socket.send(text(json!({"op": "heartbeat"}))).await.is_ok();
                }
                message = socket.next(), if open => open = matches!(message, Some(Ok(_))),
            }
        };
        solved = Some((captcha, solution));
    }
    unreachable!("the last captcha returns")
}

fn text(value: Value) -> Message {
    Message::Text(value.to_string().into())
}
