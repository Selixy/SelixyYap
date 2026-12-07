use std::{path::Path, sync::Arc};

use gpui::{AppContext, Context};
use selixyyap_gpui_kit::{EmojiSource, ListedEmojis, set_emoji_sources};
use selixyyap_words::plugin_emojis;

use crate::session::Session;

impl Session {
    pub(in crate::session) fn load_plugin_emojis(&self, cx: &mut Context<'_, Self>) {
        let offers = self.offers.read(cx).clone();
        let root = self.client.root().to_owned();
        let listing = cx.background_spawn(async move { plugin_emojis(&root, &offers) });
        cx.spawn(async move |_, cx| {
            let listed = listing.await;
            let files = listed
                .into_iter()
                .map(|(code, file)| (code, Arc::<Path>::from(file)));
            let source: Arc<dyn EmojiSource> = Arc::new(ListedEmojis::new(files));
            if let Err(error) = cx.update(|cx| set_emoji_sources(vec![source], cx)) {
                tracing::debug!(%error, "the application is closing");
            }
        })
        .detach();
    }
}
