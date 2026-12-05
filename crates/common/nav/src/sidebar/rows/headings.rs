// L'en-tête qui précède un salon : sa catégorie, ou les salons textuels et
// vocaux d'un serveur sans catégories.

use selixyyap_core::{chat::ChatRoom, i18n::tr};

#[derive(Default)]
pub(super) struct Headings<'a> {
    category: Option<(Option<&'a str>, &'a str)>,
    text: bool,
    voice: bool,
}

impl<'a> Headings<'a> {
    pub(super) fn before(&mut self, room: &'a ChatRoom) -> Option<(&'a str, &'a str)> {
        if room.network.is_bridged() {
            return None;
        }
        if room.capabilities.categories {
            let this = (room.category_id.as_deref(), room.category.as_str());
            let new = self.category.replace(this) != Some(this) && !this.1.is_empty();
            return new.then(|| (this.1, this.0.unwrap_or(this.1)));
        }
        let (listed, key) = if room.voice {
            (&mut self.voice, "sidebar.rows.voice_channels")
        } else {
            (&mut self.text, "sidebar.rows.text_channels")
        };
        if std::mem::replace(listed, true) {
            return None;
        }
        let name = tr(key);
        Some((name, name))
    }
}
