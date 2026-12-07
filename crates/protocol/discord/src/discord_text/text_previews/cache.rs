use std::{collections::VecDeque, sync::Arc};

use selixyyap_model::text_preview::TextPreview;

const TEXT_CACHE_BYTES: usize = 1024 * 1024;

#[derive(Default)]
pub(in crate::discord_text) struct TextCache {
    kept: VecDeque<(String, Arc<TextPreview>)>,
    bytes: usize,
}

impl TextCache {
    pub(in crate::discord_text) fn get(&self, url: &str) -> Option<Arc<TextPreview>> {
        self.kept
            .iter()
            .find(|(known, _)| known == url)
            .map(|(_, preview)| preview.clone())
    }

    pub(in crate::discord_text) fn insert(&mut self, url: String, preview: Arc<TextPreview>) {
        let bytes = preview.content.len();
        if bytes > TEXT_CACHE_BYTES || self.get(&url).is_some() {
            return;
        }
        while self.bytes + bytes > TEXT_CACHE_BYTES {
            let Some((_, oldest)) = self.kept.pop_front() else {
                break;
            };
            self.bytes -= oldest.content.len();
        }
        self.bytes += bytes;
        self.kept.push_back((url, preview));
    }
}
