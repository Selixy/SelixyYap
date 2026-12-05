use std::sync::Arc;

use gpui::RenderImage;
use selixyyap_core::{
    application::{Application, GifPicture, StickerPicture},
    chat::Picture,
};

use super::Shelf;

pub(in crate::conversation::overlay::picker) struct Draw<'a> {
    pub app: &'a Application,
    pub shelf: &'a mut Shelf,
    pub hover: Option<usize>,
}

fn source<'a>(app: &'a Application, url: &str) -> Option<&'a Arc<Picture>> {
    let state = &app.state;
    if let Some(picture) = state.pictures.get(url) {
        return Some(picture);
    }
    if let Some(GifPicture::Shown(picture)) = state.gifs.pictures.get(url).map(|gif| &gif.picture) {
        return Some(picture);
    }
    match state.stickers.pictures.get(url) {
        Some(StickerPicture::Shown(picture)) => Some(picture),
        _ => None,
    }
}

impl Draw<'_> {
    pub(in crate::conversation::overlay::picker) fn picture(
        &mut self,
        url: &str,
    ) -> Option<Arc<RenderImage>> {
        let picture = source(self.app, url)?;
        self.shelf.image(url, picture)
    }
}
