use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::Arc,
};

use gpui::RenderImage;
use selixyyap_core::chat::{Picture, moving_twin};

use crate::pictures::render::render;

pub const PREVIEW_PREFIX: &str = "selixyyap:preview/";

#[derive(Default)]
pub(super) struct Inner {
    pub(super) ready: HashMap<String, (Arc<RenderImage>, u32)>,
    pub(super) missing: HashSet<String>,
    pub(super) core: HashSet<String>,
    pub(super) seen: HashSet<String>,
}

#[derive(Clone, Default)]
pub struct Pictures(pub(super) Rc<RefCell<Inner>>);

impl Pictures {
    pub fn get(&self, url: &str) -> Option<Arc<RenderImage>> {
        let mut inner = self.0.borrow_mut();
        let found = inner.ready.get(url).map(|(image, _)| Arc::clone(image));
        if found.is_some() && url.starts_with(PREVIEW_PREFIX) {
            inner.seen.insert(url.to_owned());
        }
        if found.is_none() && !url.is_empty() {
            inner.missing.insert(url.to_owned());
        }
        found
    }

    pub fn plays(&self, url: &str) -> u32 {
        self.0.borrow().ready.get(url).map_or(0, |(_, plays)| *plays)
    }

    pub fn get_moving(&self, url: &str) -> Option<Arc<RenderImage>> {
        moving_twin(url)
            .and_then(|twin| self.get(&twin))
            .or_else(|| self.get(url))
    }

    pub fn missing(&self) -> Vec<String> {
        self.0.borrow().missing.iter().cloned().collect()
    }

    pub fn insert(&self, url: &str, picture: &Picture) {
        let Some(image) = render(picture) else {
            return;
        };
        let mut inner = self.0.borrow_mut();
        inner.missing.remove(url);
        let plays = picture
            .animation
            .as_ref()
            .map_or(0, |animation| animation.plays);
        inner.ready.insert(url.to_owned(), (image, plays));
    }
}
