use gpui::{App, Context, Entity, Window};
use selixyyap_chat::Pictures;
use selixyyap_core::chat::emoji_picture_by_id;
use selixyyap_gpui_kit::set_custom_emojis;

use crate::session::Session;

impl Session {
    pub fn show_custom_emojis(session: &Entity<Self>, cx: &mut App) {
        let session = session.downgrade();
        set_custom_emojis(
            move |id, cx| {
                let session = session.upgrade()?;
                session.read(cx).pictures.get(&emoji_picture_by_id(id))
            },
            cx,
        );
    }

    pub fn sync_later(session: &Entity<Self>, window: &mut Window) {
        let session = session.clone();
        window.on_next_frame(move |_, cx| {
            session.update(cx, |session, cx| session.sync_pictures(cx));
        });
    }

    pub fn forget_pictures(&mut self) {
        self.pictures = Pictures::default();
    }

    pub fn let_go_pictures(&self, cx: &mut App) {
        let held = &self.client.state().pictures;
        self.pictures.let_go_core(|url| held.contains_key(url), cx);
        self.pictures.let_go_previews(cx);
    }

    fn sync_pictures(&mut self, cx: &mut Context<'_, Self>) {
        let mut wanted = Vec::new();
        let mut filled = false;
        for url in self.pictures.missing() {
            match self.client.state().pictures.get(&url) {
                Some(picture) => {
                    self.pictures.insert_core(&url, picture);
                    filled = true;
                }
                None => wanted.push(url),
            }
        }
        self.client.want_pictures(wanted);
        if filled {
            cx.notify();
        }
    }
}
