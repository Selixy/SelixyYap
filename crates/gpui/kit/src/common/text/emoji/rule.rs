// La règle des émojis, posée une fois dans le moteur de texte de GPUI.

use std::sync::Arc;

use gpui::{App, InlinePicture, InlinePictures, PictureRoom, Pixels, RenderImage, Window, px};
use selixyyap_gpui_constants::{EmojiArt, EmojiSource, file_image, find_emojis, image};

use super::install::custom_picture;
use crate::{is_code_family, metrics};

pub(super) struct Emojis {
    pub(super) sources: Vec<Arc<dyn EmojiSource>>,
}

fn key(art: EmojiArt) -> Option<String> {
    Some(match art {
        EmojiArt::Unicode(emoji) => format!("u{emoji}"),
        EmojiArt::Discord(id) => format!("d{id}"),
        EmojiArt::File(file) => format!("f{}", file.to_str()?),
    })
}

impl InlinePictures for Emojis {
    fn find(&self, text: &str, found: &mut Vec<InlinePicture>) {
        let emojis = find_emojis(text, &self.sources);
        found.extend(emojis.into_iter().filter_map(|emoji| {
            Some(InlinePicture {
                range: emoji.range,
                key: key(emoji.art)?.into(),
            })
        }));
    }

    fn literal(&self, family: &str) -> bool {
        is_code_family(family)
    }

    fn room(&self, font_size: Pixels) -> PictureRoom {
        PictureRoom {
            side: px((f32::from(font_size) * metrics::INLINE_EMOJI_SCALE).round()),
            gap: px(0.),
        }
    }

    fn picture(
        &self,
        key: &str,
        side: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Arc<RenderImage>> {
        let (kind, name) = key.split_at_checked(1)?;
        let (side, scale) = (f32::from(side), window.scale_factor());
        match kind {
            "u" => image(name, side, scale),
            "d" => custom_picture(name, cx),
            _ => file_image(name.as_ref(), side, scale),
        }
    }
}
