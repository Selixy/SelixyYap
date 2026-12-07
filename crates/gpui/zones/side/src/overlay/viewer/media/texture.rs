use std::sync::Arc;

use gpui::{RenderImage, Window};
use selixyyap_chat::Pictures;
use selixyyap_core::chat::Picture;

const KEY: &str = "selixyyap:viewer";

#[derive(Default)]
pub struct Texture {
    key: Option<String>,
    image: Option<Arc<RenderImage>>,
}

impl Texture {
    pub fn show(
        &mut self,
        key: String,
        picture: &Picture,
        window: &mut Window,
    ) -> Option<Arc<RenderImage>> {
        if self.key.as_ref() != Some(&key) {
            self.replace(picture, window);
            self.key = Some(key);
        }
        self.image()
    }

    pub fn show_made(
        &mut self,
        key: String,
        make: impl FnOnce() -> Picture,
        window: &mut Window,
    ) -> Option<Arc<RenderImage>> {
        if self.key.as_ref() != Some(&key) {
            self.replace(&make(), window);
            self.key = Some(key);
        }
        self.image()
    }

    pub fn replace(&mut self, picture: &Picture, window: &mut Window) {
        self.clear(window);
        let cache = Pictures::default();
        cache.insert(KEY, picture);
        self.image = cache.get(KEY);
    }

    pub fn image(&self) -> Option<Arc<RenderImage>> {
        self.image.clone()
    }

    pub fn clear(&mut self, window: &mut Window) {
        self.key = None;
        if let Some(image) = self.image.take()
            && let Err(error) = window.drop_image(image)
        {
            tracing::debug!(%error, "could not free a viewed picture");
        }
    }
}
