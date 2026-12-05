use std::{collections::HashMap, sync::Arc};

use gpui::{App, RenderImage, Window};
use selixyyap_chat::Pictures;
use selixyyap_core::chat::Picture;

struct Held {
    source: usize,
    image: Arc<RenderImage>,
    used: bool,
}

#[derive(Default)]
pub(in crate::conversation::overlay::picker) struct Shelf {
    held: HashMap<String, Held>,
    spare: Vec<Arc<RenderImage>>,
}

impl Shelf {
    pub(super) fn image(&mut self, url: &str, picture: &Arc<Picture>) -> Option<Arc<RenderImage>> {
        let source = Arc::as_ptr(picture) as usize;
        if let Some(held) = self.held.get_mut(url)
            && held.source == source
        {
            held.used = true;
            return Some(held.image.clone());
        }
        let made = Pictures::default();
        made.insert(url, picture);
        let image = made.get(url)?;
        let held = Held {
            source,
            image: image.clone(),
            used: true,
        };
        if let Some(old) = self.held.insert(url.to_owned(), held) {
            self.spare.push(old.image);
        }
        Some(image)
    }

    pub(in crate::conversation::overlay::picker) fn sweep(
        &mut self,
        window: &mut Window,
        cx: &mut App,
    ) {
        let spare = &mut self.spare;
        self.held.retain(|_, held| {
            if !held.used {
                spare.push(held.image.clone());
            }
            std::mem::replace(&mut held.used, false)
        });
        for image in spare.drain(..) {
            cx.drop_image(image, Some(&mut *window));
        }
    }

    pub(in crate::conversation::overlay::picker) fn clear(
        &mut self,
        window: &mut Window,
        cx: &mut App,
    ) {
        for held in self.held.values_mut() {
            held.used = false;
        }
        self.sweep(window, cx);
    }
}
