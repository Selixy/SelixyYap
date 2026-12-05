use selixyyap_model::network::Network;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::{
    plugin,
    actor::{Bridges, Pending},
    view::Media,
    wire::Line,
};
use selixyyap_model::chat::{Event, PREVIEW_HEIGHT, PREVIEW_WIDTH, decode_picture_at};

pub fn cache_path(root: &Path, network: Network, id: &str) -> PathBuf {
    let hash = |seed: u64| {
        id.bytes().fold(seed, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
        })
    };
    let name = format!("{:016x}{:016x}", hash(0xcbf2_9ce4_8422_2325), hash(0x8422_2325_cbf2_9ce4));
    plugin::dir(root, network)
        .unwrap_or_else(|| root.join("bridges"))
        .join("media")
        .join(name)
}

impl Bridges {
    pub(super) fn fetch_media(&mut self, room: &str, items: Vec<(String, usize)>) {
        for (item, index) in items {
            let Some(open) = self.open.as_mut().filter(|open| open.room == room) else {
                return;
            };
            let Some(id) = open.attachment(&item, index).map(|file| file.id.clone()) else {
                continue;
            };
            if id.is_empty() || open.view.media.contains_key(&id) || !self.sidecars.contains_key(&Network::of(&open.room)) {
                continue;
            }
            let target = cache_path(&self.config.root, Network::of(room), &id);
            if target.exists() {
                self.media_ready(room, &id, target);
                continue;
            }
            open.view.media.insert(id.clone(), Media::Loading);
            if let Some(folder) = target.parent() {
                let _ = std::fs::create_dir_all(folder);
            }
            let params = json!({"attachment": id, "target": target});
            self.request(Network::of(&room), "media.download", params, Pending::Media { room: room.to_owned(), id, target });
        }
    }

    pub(super) fn media_replied(&mut self, room: String, id: String, target: PathBuf, line: &Line) {
        if let Some(error) = &line.error {
            tracing::warn!(%error, "the sidecar couldn't download a file");
            self.media_failed(&room, &id);
        } else {
            self.media_ready(&room, &id, target);
        }
    }

    fn media_failed(&mut self, room: &str, id: &str) {
        if let Some(open) = self.open.as_mut().filter(|open| open.room == room) {
            open.view.media.insert(id.to_owned(), Media::Failed);
            self.show_again(room);
        }
    }

    fn media_ready(&mut self, room: &str, id: &str, path: PathBuf) {
        let Some(open) = self.open.as_mut().filter(|open| open.room == room) else {
            return;
        };
        let preview = decode_picture_at(&path, PREVIEW_WIDTH, PREVIEW_HEIGHT).map(std::sync::Arc::new);
        let media = Media::Ready { path, preview };
        open.view.media.insert(id.to_owned(), media);
        self.show_again(room);
    }

    pub(super) fn show_again(&mut self, room: &str) {
        let Some(open) = self.open.as_mut().filter(|open| open.room == room) else {
            return;
        };
        open.refresh();
        let messages = open.items();
        self.emit(Event::Timeline { room: room.to_owned(), messages });
    }

    pub(super) fn save_media(&mut self, room: &str, item: &str, index: usize, path: PathBuf) {
        let Some(open) = self.open.as_ref().filter(|open| open.room == room) else {
            return;
        };
        let Some(id) = open.attachment(item, index).map(|file| file.id.clone()) else {
            return;
        };
        let cached = cache_path(&self.config.root, Network::of(room), &id);
        if cached.exists() {
            if let Err(error) = std::fs::copy(&cached, &path) {
                tracing::warn!(%error, "could not save a file");
            }
            return;
        }
        let params = json!({"attachment": id, "target": path});
        self.request(Network::of(room), "media.download", params, Pending::Nothing);
    }
}
