use std::time::Duration;

use base64::{
    Engine,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use rsa::{Oaep, RsaPrivateKey, RsaPublicKey, rand_core::OsRng};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{
    Step,
    reply::{Reply, decrypt, login, reply, scanned},
};
use crate::ready;

fn sealed(to: &RsaPublicKey, what: &[u8]) -> Value {
    let sealed = to
        .encrypt(&mut OsRng, Oaep::new::<Sha256>(), what)
        .unwrap();
    Value::String(STANDARD.encode(sealed))
}

#[test]
fn plays_the_whole_exchange_as_discord_would() {
    let key = RsaPrivateKey::new(&mut OsRng, 1024).unwrap();
    let public = b"public-der";
    let Reply::Hello(beat, init) = reply(&key, public, &json!({
        "op": "hello",
        "heartbeat_interval": 41250,
        "timeout_ms": 120000,
    }))
    .unwrap() else {
        unreachable!()
    };
    assert_eq!(beat, Some(Duration::from_millis(41250)));
    assert_eq!(init["encoded_public_key"], STANDARD.encode(public));
    let discord = key.to_public_key();
    let nonce = json!({
        "op": "nonce_proof",
        "encrypted_nonce": sealed(&discord, b"nonce"),
    });
    let proof = URL_SAFE_NO_PAD.encode(Sha256::digest(b"nonce"));
    assert_eq!(
        reply(&key, public, &nonce).unwrap(),
        Reply::Send(json!({
            "op": "nonce_proof",
            "proof": proof,
        }))
    );
    let code = json!({
        "op": "pending_remote_init",
        "fingerprint": "abc",
    });
    assert_eq!(
        reply(&key, public, &code).unwrap(),
        Reply::Show(Step::Code("https://discord.com/ra/abc".into()))
    );
    let ticket = json!({
        "op": "pending_ticket",
        "encrypted_user_payload": sealed(&discord, b"14:0:a1:alice"),
    });
    assert_eq!(
        reply(&key, public, &ticket).unwrap(),
        Reply::Show(Step::Scanned {
            name: "alice".into(),
            avatar: ready::avatar("14", Some("a1")),
        })
    );
    let login_message = json!({
        "op": "pending_login",
        "ticket": "t",
    });
    assert_eq!(
        reply(&key, public, &login_message).unwrap(),
        Reply::Trade("t".into())
    );
    let finish = json!({
        "op": "pending_finish",
        "encrypted_token": sealed(&discord, b"tok"),
    });
    assert_eq!(
        reply(&key, public, &finish).unwrap(),
        Reply::Login("tok".into())
    );
    assert_eq!(
        reply(&key, public, &json!({"op": "cancel"})).unwrap(),
        Reply::Cancelled
    );
    assert_eq!(
        reply(&key, public, &json!({"op": "heartbeat_ack"})).unwrap(),
        Reply::Nothing
    );
}

#[test]
fn reads_the_login_and_refuses_what_it_cannot_read() {
    let key = RsaPrivateKey::new(&mut OsRng, 1024).unwrap();
    let discord = key.to_public_key();
    assert_eq!(
        login(&key, &sealed(&discord, b"selixyyap-token")).unwrap(),
        "selixyyap-token"
    );
    assert!(login(&key, &sealed(&discord, b"two words")).is_err());
    assert!(decrypt(&key, &Value::String("not base64!".into())).is_err());
    let other = RsaPrivateKey::new(&mut OsRng, 1024).unwrap();
    assert!(decrypt(&key, &sealed(&other.to_public_key(), b"x")).is_err());
    let nonce = json!({"op": "nonce_proof"});
    assert!(reply(&key, b"k", &nonce).is_err());
}

#[test]
fn reads_who_scanned() {
    assert_eq!(
        scanned("1400000000000000001:0:alice1:alice"),
        Step::Scanned {
            name: "alice".into(),
            avatar: ready::avatar("1400000000000000001", Some("alice1")),
        }
    );
    let Step::Scanned { avatar, .. } = scanned("1400000000000000001:0::bob:by") else {
        unreachable!()
    };
    assert_eq!(avatar, ready::avatar("1400000000000000001", None));
}
