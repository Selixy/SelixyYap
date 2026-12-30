use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

use crate::{
    accounts::{
        Account, Roster, accepted,
        store::{Memory, Vault},
        token_entry,
    },
    api::Api,
};

#[test]
fn signs_out_and_keeps_the_account_with_its_login() {
    let vault = Memory::default();
    let account = Account {
        id: "1".into(),
        name: "first".into(),
        avatar: None,
        root_folder: false,
    };
    let mut roster = Roster::default();
    roster.add(&vault, "t1", account.clone()).unwrap();
    roster.sign_out(&vault).unwrap();
    let kept = Roster::read(&vault).unwrap();
    assert_eq!(kept.active, None);
    assert_eq!(kept.accounts, vec![account]);
    assert_eq!(vault.get(&token_entry("1")).unwrap().as_deref(), Some("t1"));
}

#[tokio::test]
async fn a_login_discord_answers_401_to_must_log_in_again() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        for (status, body) in [
            (
                "401 Unauthorized",
                r#"{"message":"401: Unauthorized","code":0}"#,
            ),
            (
                "200 OK",
                r#"{"id":"1","username":"lorem","global_name":null}"#,
            ),
            (
                "200 OK",
                r#"{"id":"1","username":"lorem","global_name":null}"#,
            ),
        ] {
            let (mut socket, _) = listener.accept().await.unwrap();
            let _ = socket.read(&mut [0; 4096]).await;
            let answer = format!(
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            socket.write_all(answer.as_bytes()).await.unwrap();
        }
    });
    let api = || {
        let mut api = Api::new("saved".into()).unwrap();
        api.base = format!("http://{address}/api/v9");
        api
    };
    assert!(!accepted(&api(), "1").await, "Discord answered 401");
    assert!(accepted(&api(), "1").await, "Discord knows the account");
    assert!(
        !accepted(&api(), "2").await,
        "the login names another account"
    );
}
