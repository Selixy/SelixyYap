use std::{rc::Rc, sync::Arc};

use gpui::{App, Global, RenderImage};
use selixyyap_gpui_constants::EmojiSource;

use super::rule::Emojis;

type Lookup = Rc<dyn Fn(&str, &App) -> Option<Arc<RenderImage>>>;

struct CustomEmojis(Lookup);

impl Global for CustomEmojis {}

pub fn set_custom_emojis(
    lookup: impl Fn(&str, &App) -> Option<Arc<RenderImage>> + 'static,
    cx: &mut App,
) {
    cx.set_global(CustomEmojis(Rc::new(lookup)));
}

pub(super) fn custom_picture(id: &str, cx: &App) -> Option<Arc<RenderImage>> {
    let lookup = cx.try_global::<CustomEmojis>()?.0.clone();
    lookup(id, cx)
}

pub fn set_emoji_sources(sources: Vec<Arc<dyn EmojiSource>>, cx: &mut App) {
    cx.text_system()
        .set_inline_pictures(Arc::new(Emojis { sources }));
    cx.refresh_windows();
}
