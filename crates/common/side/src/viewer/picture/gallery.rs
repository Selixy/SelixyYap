use std::sync::Arc;

use selixyyap_core::{
    chat::{ChatMessage, Picture},
    i18n::tr,
};

pub type FullPicture = Option<Result<Arc<Picture>, &'static str>>;

pub fn gallery(message: &ChatMessage, videos: bool) -> Vec<usize> {
    message
        .attachments
        .iter()
        .enumerate()
        .filter(|(_, attachment)| attachment.image || (videos && attachment.video))
        .map(|(index, _)| index)
        .collect()
}

pub fn gallery_place(shown: &[usize], index: usize) -> Option<String> {
    let place = shown.iter().position(|&known| known == index)?;
    (shown.len() > 1).then(|| format!("{} / {}", place + 1, shown.len()))
}

pub fn full_picture_note(loaded: Option<&FullPicture>) -> &'static str {
    match loaded {
        Some(Some(Err(error))) => error,
        Some(None) => tr("image_viewer.loading_the_full_image"),
        _ => "",
    }
}
