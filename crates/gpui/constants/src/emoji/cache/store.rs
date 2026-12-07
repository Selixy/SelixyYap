use std::{borrow::Cow, cell::RefCell, collections::HashMap, path::Path, sync::Arc};

use gpui::RenderImage;

use super::scaled::render;
use crate::emoji::pack::png;

const CAPACITY: usize = 512;

type Bytes<'a> = Box<dyn FnOnce() -> Option<Cow<'static, [u8]>> + 'a>;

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

    fn image(
        &mut self,
        name: &str,
        pixels: u32,
        read: impl FnOnce() -> Option<Arc<RenderImage>>,
    ) -> Option<Arc<RenderImage>> {
        self.tick += 1;
        let tick = self.tick;
        let key = (name.to_owned(), pixels);
        if let Some(held) = self.held.get_mut(&key) {
            held.used = tick;
            return held.image.clone();
        }
        if self.held.len() >= CAPACITY {
            self.evict();
        }
        let image = read();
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

fn held(name: &str, side: f32, scale: f32, bytes: Bytes<'_>) -> Option<Arc<RenderImage>> {
    let pixels = (side * scale).round().max(1.0) as u32;
    STORE.with(|store| {
        store
            .borrow_mut()
            .image(name, pixels, || render(&bytes()?, pixels))
    })
}

pub fn image(emoji: &str, side: f32, scale: f32) -> Option<Arc<RenderImage>> {
    held(
        emoji,
        side,
        scale,
        Box::new(|| png(emoji).map(Cow::Borrowed)),
    )
}

pub fn file_image(file: &Path, side: f32, scale: f32) -> Option<Arc<RenderImage>> {
    let name = file.to_str()?;
    held(
        name,
        side,
        scale,
        Box::new(|| std::fs::read(file).ok().map(Cow::Owned)),
    )
}
