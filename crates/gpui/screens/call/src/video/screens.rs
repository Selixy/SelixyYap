use std::{collections::HashMap, sync::Arc};

use gpui::{RenderImage, SharedString, Window};

use super::Source;

pub(crate) struct Wanted {
    pub(crate) key: SharedString,
    pub(crate) source: Source,
    pub(crate) size: (u32, u32),
    pub(crate) large: bool,
}

struct Shown {
    source: Source,
    image: Option<Arc<RenderImage>>,
}

#[derive(Default)]
pub(crate) struct Screens {
    shown: HashMap<SharedString, Shown>,
}

fn free(image: Option<Arc<RenderImage>>, window: &mut Window) {
    if let Some(image) = image
        && let Err(error) = window.drop_image(image)
    {
        tracing::debug!(%error, "could not free a call picture");
    }
}

impl Screens {
    pub(crate) fn place(&mut self, wanted: Vec<Wanted>, window: &mut Window) {
        let mut before = std::mem::take(&mut self.shown);
        for wanted in wanted {
            let kept = before.remove(&wanted.key);
            let image = match kept {
                Some(kept) if kept.source.same(&wanted.source) => kept.image,
                other => {
                    if let Some(other) = other {
                        other.source.show(None, false);
                        free(other.image, window);
                    }
                    None
                }
            };
            wanted.source.show(Some(wanted.size), wanted.large);
            let shown = Shown {
                source: wanted.source,
                image,
            };
            self.shown.insert(wanted.key, shown);
        }
        for gone in before.into_values() {
            gone.source.show(None, false);
            free(gone.image, window);
        }
        self.take(window);
    }

    pub(crate) fn take(&mut self, window: &mut Window) -> bool {
        let mut fresh = false;
        for shown in self.shown.values_mut() {
            if let Some(image) = shown.source.take() {
                free(shown.image.replace(image), window);
                fresh = true;
            }
        }
        fresh
    }

    pub(crate) fn image(&self, key: &str) -> Option<Arc<RenderImage>> {
        self.shown.get(key)?.image.clone()
    }
}

impl Drop for Screens {
    fn drop(&mut self) {
        for shown in self.shown.values() {
            shown.source.show(None, false);
        }
    }
}
