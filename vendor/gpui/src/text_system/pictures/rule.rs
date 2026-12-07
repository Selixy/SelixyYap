use crate::{App, GlyphId, Pixels, RenderImage, SharedString, Window};
use parking_lot::RwLock;
use std::{
    ops::Range,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

const PICTURE_GLYPH: u32 = 1 << 31;

/// A stretch of a text that is drawn as a picture.
pub struct InlinePicture {
    /// The bytes of the text the picture stands for.
    pub range: Range<usize>,
    /// What [`InlinePictures::picture`] is asked for.
    pub key: SharedString,
}

/// The room a picture takes in a line.
#[derive(Clone, Copy)]
pub struct PictureRoom {
    /// Width and height of the picture.
    pub side: Pixels,
    /// Space on each side of it.
    pub gap: Pixels,
}

/// Which stretches of any shaped text are pictures, and what draws them.
pub trait InlinePictures: 'static + Send + Sync {
    /// Pushes the pictures of `text`, in order and without overlap.
    fn find(&self, text: &str, found: &mut Vec<InlinePicture>);
    /// Whether text of this font family is left as written.
    fn literal(&self, family: &str) -> bool;
    /// The room of a picture in text of this size.
    fn room(&self, font_size: Pixels) -> PictureRoom;
    /// The picture of a key, `None` while there is nothing to draw.
    fn picture(
        &self,
        key: &str,
        side: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Arc<RenderImage>>;
}

#[derive(Default)]
pub(crate) struct PictureRule {
    source: RwLock<Option<Arc<dyn InlinePictures>>>,
    keys: RwLock<Vec<SharedString>>,
    generation: AtomicUsize,
}

impl PictureRule {
    pub(crate) fn set(&self, source: Arc<dyn InlinePictures>) {
        *self.source.write() = Some(source);
        self.generation.fetch_add(1, Ordering::Release);
    }

    pub(crate) fn generation(&self) -> usize {
        self.generation.load(Ordering::Acquire)
    }

    pub(crate) fn source(&self) -> Option<Arc<dyn InlinePictures>> {
        self.source.read().clone()
    }

    pub(crate) fn glyph(&self, key: &SharedString) -> GlyphId {
        let mut keys = self.keys.write();
        let at = keys.iter().position(|known| known == key).unwrap_or_else(|| {
            keys.push(key.clone());
            keys.len() - 1
        });
        GlyphId(PICTURE_GLYPH | at as u32)
    }

    pub(crate) fn key(&self, glyph: GlyphId) -> Option<SharedString> {
        self.keys
            .read()
            .get((glyph.0 & !PICTURE_GLYPH) as usize)
            .cloned()
    }
}

impl GlyphId {
    /// Whether this glyph is the room of an inline picture rather than a glyph of a font.
    pub fn is_picture(self) -> bool {
        self.0 & PICTURE_GLYPH != 0
    }
}
