use std::{collections::HashMap, sync::Arc};

use super::wire::{Attachment, Message};
use selixyyap_model::chat::{Picture, PREVIEW_HEIGHT, PREVIEW_WIDTH, Receipt, decode_picture};

#[derive(Clone, Debug, Default)]
pub struct Person {
    pub name: String,
    pub avatar: String,
}

pub use selixyyap_model::media::Media;

#[derive(Clone, Default)]
pub struct View {
    pub trusted: bool,
    pub vouched: bool,
    pub refused: bool,
    pub peer_avatar: Option<String>,
    pub people: HashMap<String, Person>,
    pub names: HashMap<String, String>,
    pub me: Option<String>,
    pub media: HashMap<String, Media>,
    pub thumbs: HashMap<String, Arc<Picture>>,
    pub levels: HashMap<String, Receipt>,
}

const DATA_JPEG: &str = "data:image/jpeg;base64,";

impl View {
    pub fn take(&mut self, wire: &Message) {
        if wire.mine {
            self.trusted = true;
            if !wire.sender.is_empty() {
                self.me = Some(wire.sender.clone());
            }
        }
        if !wire.mine && !wire.sender.is_empty() && !wire.sender_name.is_empty() {
            self.names
                .entry(wire.sender.clone())
                .or_insert_with(|| wire.sender_name.clone());
        }
        for attachment in &wire.attachments {
            self.keep_thumb(attachment);
        }
    }

    fn keep_thumb(&mut self, attachment: &Attachment) {
        let Some(data) = attachment.thumb.strip_prefix(DATA_JPEG) else {
            return;
        };
        if attachment.id.is_empty() || self.thumbs.contains_key(&attachment.id) {
            return;
        }
        use base64::{Engine as _, engine::general_purpose::STANDARD};
        let picture = STANDARD
            .decode(data)
            .ok()
            .and_then(|bytes| decode_picture(&bytes, PREVIEW_WIDTH, PREVIEW_HEIGHT));
        if let Some(picture) = picture {
            self.thumbs.insert(attachment.id.clone(), Arc::new(picture));
        }
    }

    pub fn trusts(&self) -> bool {
        !self.refused && (self.trusted || self.vouched)
    }

    pub fn person(&self, wire: &Message) -> Option<&Person> {
        let key = if wire.mine { self.me.as_deref()? } else { &wire.sender };
        self.people.get(key)
    }
}
