use reqwest::Method;
use serde_json::json;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

use crate::api::Api;

async fn fake(count: usize) -> (String, tokio::task::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let address = listener.local_addr().expect("an address");
    let lines = tokio::spawn(async move {
        let mut lines = vec![];
        for _ in 0..count {
            let (mut socket, _) = listener.accept().await.expect("a request");
            let mut chunk = [0; 4096];
            let got = socket.read(&mut chunk).await.expect("bytes");
            let text = String::from_utf8_lossy(&chunk[..got]).into_owned();
            lines.push(text.lines().next().unwrap_or_default().to_owned());
            let answer = b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}";
            socket.write_all(answer).await.expect("an answer");
        }
        lines
    });
    (format!("http://{address}/api/v9"), lines)
}

#[tokio::test]
async fn templates_are_made_synced_and_deleted_on_their_routes() {
    let (base, lines) = fake(4).await;
    let mut api = Api::anonymous().expect("a client");
    api.base = base;
    let body = json!({ "name": "Club" });
    api.templates("7").await.expect("listed");
    api.create_template("7", &body).await.expect("made");
    for method in [Method::PUT, Method::DELETE] {
        api.change_template(method, ("7", "abc"), None)
            .await
            .expect("changed");
    }
    assert_eq!(
        lines.await.expect("the lines"),
        [
            "GET /api/v9/guilds/7/templates HTTP/1.1",
            "POST /api/v9/guilds/7/templates HTTP/1.1",
            "PUT /api/v9/guilds/7/templates/abc HTTP/1.1",
            "DELETE /api/v9/guilds/7/templates/abc HTTP/1.1",
        ]
    );
}
