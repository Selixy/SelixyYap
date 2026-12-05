use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};

use super::{SIZES, item::Item, run::run};
use crate::{Chosen, Shown, logo::logo};

pub struct Tray {
    updates: mpsc::Sender<Shown>,
    online: Arc<AtomicBool>,
}

impl Tray {
    pub fn start(chosen: Chosen) -> Option<Self> {
        let icons = |unread| {
            SIZES
                .iter()
                .filter_map(|&size| logo(size, unread))
                .map(|pixels| ksni::Icon {
                    width: pixels.width as i32,
                    height: pixels.height as i32,
                    data: pixels
                        .pixels
                        .chunks_exact(4)
                        .flat_map(|pixel| [pixel[3], pixel[0], pixel[1], pixel[2]])
                        .collect(),
                })
                .collect()
        };
        let online = Arc::new(AtomicBool::new(false));
        let item = Item {
            shown: Shown::default(),
            icons: [icons(false), icons(true)],
            chosen,
            online: online.clone(),
        };
        let (updates, shown) = mpsc::channel();
        let started = std::thread::Builder::new()
            .name("selixyyap-tray".into())
            .spawn(move || run(item, shown));
        if let Err(error) = started {
            tracing::warn!(%error, "could not start the tray icon");
            return None;
        }
        Some(Self { updates, online })
    }

    pub fn available(&self) -> bool {
        self.online.load(Ordering::Relaxed)
    }

    pub fn show(&self, shown: Shown) {
        let _ = self.updates.send(shown);
    }
}
