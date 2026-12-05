use std::{cell::RefCell, collections::HashMap, sync::Arc};

use gpui::RenderImage;

use super::scaled::render;

const CAPACITY: usize = 512;

struct Held {
    image: Option<Arc<RenderImage>>,
    used: u64,
}

#[derive(Default)]
struct Store {
    held: HashMap<(String, u32), Held>,
    tick: u64,
}

thread_local! {
    static STORE: RefCell<Store> = RefCell::default();
}

impl Store {
    fn evict(&mut self) {
        let mut stamps: Vec<u64> = self.held.values().map(|held| held.used).collect();
        stamps.sort_unstable();
        let limit = stamps[stamps.len() / 2];
        self.held.retain(|_, held| held.used > limit);
    }

    fn image(&mut self, emoji: &str, pixels: u32) -> Option<Arc<RenderImage>> {
        self.tick += 1;
        let tick = self.tick;
        let key = (emoji.to_owned(), pixels);
        if let Some(held) = self.held.get_mut(&key) {
            held.used = tick;
            return held.image.clone();
        }
        if self.held.len() >= CAPACITY {
            self.evict();
        }
        let image = render(emoji, pixels);
        self.held.insert(
            key,
            Held {
                image: image.clone(),
                used: tick,
            },
        );
        image
    }
}

pub fn image(emoji: &str, side: f32, scale: f32) -> Option<Arc<RenderImage>> {
    let pixels = (side * scale).round().max(1.0) as u32;
    STORE.with(|store| store.borrow_mut().image(emoji, pixels))
}
