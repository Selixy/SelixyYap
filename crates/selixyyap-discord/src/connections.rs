use std::time::Duration;

use reqwest::Client;
use tokio::sync::OnceCell;

const HOSTS: [&str; 2] = ["cdn.discordapp.com", "media.discordapp.net"];

const WAIT: Duration = Duration::from_secs(15);

#[derive(Default)]
pub(crate) struct Hosts {
    ready: [OnceCell<()>; HOSTS.len()],
}

impl Hosts {
    pub(crate) async fn ready(&self, http: &Client, url: &str) {
        let Some(at) = HOSTS.iter().position(|host| {
            url.strip_prefix("https://")
                .is_some_and(|rest| rest.starts_with(*host))
        }) else {
            return;
        };
        self.ready[at]
            .get_or_init(|| async {
                let request = http.head(format!("https://{}/", HOSTS[at])).send();
                let _ = tokio::time::timeout(WAIT, request).await;
            })
            .await;
    }

    pub(crate) async fn open(&self, http: &Client) {
        for host in HOSTS {
            self.ready(http, &format!("https://{host}/")).await;
        }
    }
}
