use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, PoisonError},
};

use selixyyap_discord::message::{Attachment, Message, Shown};
use selixyyap_model::text_preview::{TextPreview, TextState, previewable};

use crate::discord_text::open_channel::OpenChannel;

#[derive(Default)]
pub(in crate::discord_text) struct Texts {
    pub(super) came: HashMap<String, Option<Arc<TextPreview>>>,
    pub(super) requested: HashSet<String>,
}

impl Texts {
    pub(in crate::discord_text) fn clear(&mut self) {
        self.came.clear();
        self.requested.clear();
    }
}

pub(in crate::discord_text) fn has_text(attachment: &Attachment) -> bool {
    attachment.shown == Shown::Message
        && !attachment.image
        && attachment.video_url.is_none()
        && previewable(&attachment.name)
}

impl OpenChannel {
    pub(in crate::discord_text) fn text_of(
        &self,
        message: &Message,
        attachment: &Attachment,
    ) -> TextState {
        if !has_text(attachment) {
            return TextState::None;
        }
        let url: &str = &attachment.url;
        if let Some(came) = self.texts.came.get(url) {
            return came.clone().map_or(TextState::None, TextState::Ready);
        }
        let previews = self.previews.lock().unwrap_or_else(PoisonError::into_inner);
        match previews.texts.get(url) {
            Some(kept) => TextState::Ready(kept),
            None if self.visible.contains(&message.order()) => TextState::Loading,
            None => TextState::None,
        }
    }
}
