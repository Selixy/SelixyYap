use std::{
    collections::HashSet,
    sync::{Arc, PoisonError},
};

use selixyyap_discord::service::Discord;
use selixyyap_model::text_preview::{TEXT_HEAD_LAST_BYTE, TextPreview};
use tokio::sync::mpsc::UnboundedSender;

use super::has_text;
use crate::discord_text::{Done, open_channel::OpenChannel};

impl OpenChannel {
    pub(in crate::discord_text) fn fetch_texts(
        &mut self,
        discord: &Discord,
        done: &UnboundedSender<Done>,
    ) {
        for url in self.visible_texts() {
            let kept = self
                .previews
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .texts
                .get(&url)
                .is_some();
            if kept || !self.texts.requested.insert(url.clone()) {
                continue;
            }
            let (discord, done, room) = (discord.clone(), done.clone(), self.room.clone());
            self.tasks.spawn(async move {
                let head = discord.download_head(&url, TEXT_HEAD_LAST_BYTE).await;
                let preview = head
                    .inspect_err(|error| tracing::debug!(%error, "no text preview"))
                    .ok()
                    .map(|head| {
                        let kind = head.content_type.as_deref();
                        Arc::new(TextPreview::from_head(&head.bytes, head.left, kind))
                    });
                let _ = done.send(Done::Text { room, url, preview });
            });
        }
    }

    pub(in crate::discord_text) fn text(&mut self, url: String, preview: Option<Arc<TextPreview>>) {
        if !self.texts.requested.contains(&url) {
            return;
        }
        if let Some(preview) = &preview {
            self.previews
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .texts
                .insert(url.clone(), preview.clone());
        }
        for (order, message) in &self.shown.messages {
            if message.attachments.iter().any(|file| *file.url == *url) {
                self.rendered.remove(order);
            }
        }
        self.texts.came.insert(url, preview);
    }

    fn visible_texts(&self) -> Vec<String> {
        self.shown
            .messages
            .iter()
            .filter(|(order, _)| self.visible.contains(order))
            .flat_map(|(_, message)| &message.attachments)
            .filter(|attachment| has_text(attachment))
            .map(|attachment| attachment.url.to_string())
            .collect()
    }

    pub(in crate::discord_text) fn keep_visible_texts(&mut self) {
        let urls: HashSet<String> = self.visible_texts().into_iter().collect();
        self.texts.came.retain(|url, _| urls.contains(url));
        self.texts.requested.retain(|url| urls.contains(url));
    }
}
