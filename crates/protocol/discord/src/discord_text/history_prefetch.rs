use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use selixyyap_discord::{
    api::Span,
    message::{Message, Shown},
    service::Discord,
};
use selixyyap_model::chat::MAX_PREVIEW_DOWNLOAD_BYTES;
use futures_util::StreamExt;
use tokio::sync::Semaphore;

use crate::discord::{self, locked};

const AGAIN_AFTER: Duration = Duration::from_secs(60);
const WAIT_LIMIT: Duration = Duration::from_secs(2);
const IN_FLIGHT: usize = 3;
const PICTURE_MESSAGES: usize = 12;
const PICTURES_AT_ONCE: usize = 4;

struct Shared {
    fetched: Mutex<HashMap<String, Instant>>,
    slots: Semaphore,
}

pub(super) struct HistoryPrefetch {
    shared: Arc<Shared>,
}

impl Default for HistoryPrefetch {
    fn default() -> Self {
        Self {
            shared: Arc::new(Shared {
                fetched: Mutex::default(),
                slots: Semaphore::new(IN_FLIGHT),
            }),
        }
    }
}

fn pictures(discord: &Discord, guild: &str, messages: &[Message]) -> Vec<String> {
    let newest = &messages[messages.len().saturating_sub(PICTURE_MESSAGES)..];
    let mut seen = HashSet::new();
    let mut urls = Vec::new();
    for message in newest.iter().rev() {
        let attached = message
            .attachments
            .iter()
            .filter(|attachment| attachment.shown == Shown::Message)
            .filter_map(|attachment| attachment.preview_url.clone());
        let avatar = discord.avatar(Some(guild), &message.author_id);
        for url in attached.chain([avatar]) {
            if seen.insert(url.clone()) {
                urls.push(url);
            }
        }
    }
    urls
}

impl HistoryPrefetch {
    pub(super) fn start(&mut self, discord: &Discord, room: String) {
        let Some((guild, channel)) = discord::parse_room(&room) else {
            return;
        };
        let (guild, channel) = (guild.to_owned(), channel.to_owned());
        {
            let mut fetched = locked(&self.shared.fetched);
            fetched.retain(|_, at| at.elapsed() < AGAIN_AFTER);
            if fetched.contains_key(&room) {
                return;
            }
            fetched.insert(room.clone(), Instant::now());
        }
        let (discord, shared) = (discord.clone(), self.shared.clone());
        tokio::spawn(async move {
            let waited = tokio::time::timeout(WAIT_LIMIT, shared.slots.acquire()).await;
            let Ok(Ok(_slot)) = waited else {
                locked(&shared.fetched).remove(&room);
                return;
            };
            let started = Instant::now();
            match discord.history(&guild, &channel, Span::Latest).await {
                Ok(page) => {
                    tracing::debug!(
                        elapsed_ms = started.elapsed().as_millis() as u64,
                        "a channel's newest messages were fetched for the cache"
                    );
                    let urls = pictures(&discord, &guild, &page.messages);
                    let _ = tokio::task::spawn_blocking(move || {
                        selixyyap_discord::cache::merge_messages(&channel, page.messages);
                    })
                    .await;
                    futures_util::stream::iter(urls)
                        .for_each_concurrent(PICTURES_AT_ONCE, |url| {
                            let discord = discord.clone();
                            async move {
                                let _ = discord.download(&url, MAX_PREVIEW_DOWNLOAD_BYTES).await;
                            }
                        })
                        .await;
                }
                Err(error) => {
                    locked(&shared.fetched).remove(&room);
                    tracing::debug!(%error, "a channel's messages didn't prefetch");
                }
            }
        });
    }
}
