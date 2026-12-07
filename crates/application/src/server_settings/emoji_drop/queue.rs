use std::path::PathBuf;

use selixyyap_model::chat::ServerPicture;

use crate::{Application, Effect, EmojiInput, EmojiPage, SettingsPage};

impl EmojiPage {
    pub fn skips_editor(&self) -> bool {
        self.dropping
            && self
                .upload
                .as_ref()
                .is_some_and(|upload| upload.error.is_none())
    }
}

impl Application {
    pub(crate) fn drop_emojis(&mut self, paths: Vec<PathBuf>) -> Vec<Effect> {
        let Some(page) = self.dropped_page() else {
            return vec![];
        };
        page.dropped.extend(paths);
        self.advance_emoji_drop()
    }

    pub(crate) fn advance_emoji_drop(&mut self) -> Vec<Effect> {
        let reading = self
            .state
            .server_settings
            .as_ref()
            .is_some_and(|settings| settings.reading.is_some());
        let Some(page) = self.dropped_page() else {
            return vec![];
        };
        if let Some(upload) = &page.upload {
            if page.dropping && !upload.saving && upload.error.is_none() {
                return self.emoji_input(EmojiInput::Finish);
            }
            return vec![];
        }
        if reading {
            return vec![];
        }
        let next = page.dropped.pop_front();
        page.dropping = next.is_some();
        match next {
            Some(path) => self.pick_server_picture(ServerPicture::Emoji, path),
            None => vec![],
        }
    }

    fn dropped_page(&mut self) -> Option<&mut EmojiPage> {
        match self.state.server_settings.as_mut()?.page.as_mut()? {
            SettingsPage::Emoji(page) => Some(page),
            _ => None,
        }
    }
}
