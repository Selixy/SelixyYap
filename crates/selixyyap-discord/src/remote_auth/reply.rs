use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use base64::{
    Engine,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use rsa::{Oaep, RsaPrivateKey};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::Step;
use crate::ready;

#[derive(Debug, PartialEq)]
pub(super) enum Reply {
    Hello(Option<Duration>, Value),
    Send(Value),
    Show(Step),
    Trade(String),
    Login(String),
    Cancelled,
    Nothing,
}

pub(super) fn reply(key: &RsaPrivateKey, public: &[u8], message: &Value) -> Result<Reply> {
    Ok(match message["op"].as_str().unwrap_or_default() {
        "hello" => Reply::Hello(
            message["heartbeat_interval"]
                .as_u64()
                .map(|interval| Duration::from_millis(interval.max(1_000))),
            json!({
                "op": "init",
                "encoded_public_key": STANDARD.encode(public),
            }),
        ),
        "nonce_proof" => {
            let nonce = decrypt(key, &message["encrypted_nonce"])?;
            let proof = URL_SAFE_NO_PAD.encode(Sha256::digest(&nonce));
            Reply::Send(json!({
                "op": "nonce_proof",
                "proof": proof,
            }))
        }
        "pending_remote_init" => {
            let fingerprint = message["fingerprint"]
                .as_str()
                .context("Discord's login service sent no code")?;
            Reply::Show(Step::Code(format!("https://discord.com/ra/{fingerprint}")))
        }
        "pending_ticket" => {
            let payload = decrypt(key, &message["encrypted_user_payload"])?;
            Reply::Show(scanned(&String::from_utf8_lossy(&payload)))
        }
        "pending_login" => Reply::Trade(
            message["ticket"]
                .as_str()
                .context("Discord's login service sent no ticket")?
                .to_owned(),
        ),
        "pending_finish" => Reply::Login(login(key, &message["encrypted_token"])?),
        "cancel" => Reply::Cancelled,
        _ => Reply::Nothing,
    })
}

pub(super) fn decrypt(key: &RsaPrivateKey, encrypted: &Value) -> Result<Vec<u8>> {
    let encrypted = STANDARD
        .decode(
            encrypted
                .as_str()
                .context("Discord's login service sent nothing to read")?,
        )
        .context("could not read Discord's login service")?;
    key.decrypt(Oaep::new::<Sha256>(), &encrypted)
        .map_err(|_| anyhow!("could not read what Discord's login service sent"))
}

pub(super) fn login(key: &RsaPrivateKey, encrypted: &Value) -> Result<String> {
    let token = String::from_utf8(decrypt(key, encrypted)?)
        .context("Discord's login service sent a login SelixyYap can't read")?;
    if token.is_empty() || token.contains(char::is_whitespace) {
        bail!("Discord's login service sent a login SelixyYap can't read");
    }
    Ok(token)
}

pub(super) fn scanned(payload: &str) -> Step {
    let mut parts = payload.splitn(4, ':');
    let id = parts.next().unwrap_or_default();
    let _discriminator = parts.next();
    let avatar = parts.next().filter(|hash| !hash.is_empty() && *hash != "0");
    let name = parts.next().unwrap_or_default().to_owned();
    Step::Scanned {
        name,
        avatar: ready::avatar(id, avatar),
    }
}
