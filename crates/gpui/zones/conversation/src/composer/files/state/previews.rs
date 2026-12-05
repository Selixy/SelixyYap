use std::path::PathBuf;

use gpui::{Context, Window};
use selixyyap_chat::Pictures;
use selixyyap_core::chat::{Picture, decode_picture_at};

use super::Files;

const PREVIEW_SIDE: u32 = 240;

impl Files {
    pub(super) fn forget(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let staged = &self.staged;
        self.previews.retain(|path, image| {
            let kept = staged.iter().any(|file| &file.path == path);
            if !kept && let Some(image) = image.take() {
                cx.drop_image(image, Some(&mut *window));
            }
            kept
        });
    }

    pub(super) fn prepare(&mut self, cx: &mut Context<'_, Self>) {
        for file in self.staged.iter().filter(|file| file.image) {
            if self.previews.contains_key(&file.path) {
                continue;
            }
            self.previews.insert(file.path.clone(), None);
            let path = file.path.clone();
            cx.spawn(async move |this, cx| {
                let read = path.clone();
                let picture = cx
                    .background_executor()
                    .spawn(async move { decode_picture_at(&read, PREVIEW_SIDE, PREVIEW_SIDE) })
                    .await;
                if let Some(picture) = picture {
                    this.update(cx, |files, cx| files.show(path, &picture, cx))
                        .ok();
                }
            })
            .detach();
        }
    }

    fn show(&mut self, path: PathBuf, picture: &Picture, cx: &mut Context<'_, Self>) {
        let Some(slot) = self.previews.get_mut(&path) else {
            return;
        };
        let key = path.to_string_lossy();
        let store = Pictures::default();
        store.insert(&key, picture);
        *slot = store.get(&key);
        cx.notify();
    }
}
