use std::sync::Arc;

use gpui::{App, RenderImage};

use super::pictures::{PREVIEW_PREFIX, Pictures};

impl Pictures {
    pub fn insert_core(&self, url: &str, picture: &selixyyap_core::chat::Picture) {
        self.insert(url, picture);
        let mut inner = self.0.borrow_mut();
        if inner.ready.contains_key(url) {
            inner.core.insert(url.to_owned());
        }
    }

    pub fn let_go_core(&self, kept: impl Fn(&str) -> bool, cx: &mut App) {
        let mut inner = self.0.borrow_mut();
        let gone: Vec<String> = inner
            .core
            .iter()
            .filter(|url| !kept(url))
            .cloned()
            .collect();
        let images: Vec<Arc<RenderImage>> = gone
            .iter()
            .filter_map(|url| {
                inner.core.remove(url);
                inner.ready.remove(url).map(|(image, _)| image)
            })
            .collect();
        drop(inner);
        for image in images {
            cx.drop_image(image, None);
        }
    }

    pub fn let_go_previews(&self, cx: &mut App) {
        let mut inner = self.0.borrow_mut();
        let seen = std::mem::take(&mut inner.seen);
        let gone: Vec<String> = inner
            .ready
            .keys()
            .filter(|url| url.starts_with(PREVIEW_PREFIX) && !seen.contains(*url))
            .cloned()
            .collect();
        let images: Vec<Arc<RenderImage>> = gone
            .iter()
            .filter_map(|url| inner.ready.remove(url).map(|(image, _)| image))
            .collect();
        drop(inner);
        for image in images {
            cx.drop_image(image, None);
        }
    }
}
