use std::{collections::HashMap, path::Path, sync::Arc};

use selixyyap_model::chat::{PREVIEW_HEIGHT, PREVIEW_WIDTH, Picture, decode_picture_at};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Media {
    Image,
    Video,
}

pub(super) type Shown = Option<((u32, u32), Picture)>;

pub(super) type Handover = HashMap<String, Vec<Option<Arc<Picture>>>>;

pub(super) fn media(name: &str) -> Option<Media> {
    let extension = Path::new(name).extension()?.to_str()?.to_ascii_lowercase();
    match extension.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" => Some(Media::Image),
        "mp4" | "mov" | "webm" => Some(Media::Video),
        _ => None,
    }
}

pub(super) fn dimensions(path: &Path, media: Option<Media>) -> Option<(u32, u32)> {
    match media? {
        Media::Image => image::image_dimensions(path).ok(),
        Media::Video => None,
    }
}

pub(super) fn preview(path: &Path, media: Media) -> Shown {
    match media {
        Media::Image => {
            let side = image::image_dimensions(path).ok()?;
            Some((side, decode_picture_at(path, PREVIEW_WIDTH, PREVIEW_HEIGHT)?))
        }
        Media::Video => {
            selixyyap_playback::still::still_at(path, PREVIEW_WIDTH, PREVIEW_HEIGHT)
        }
    }
}
