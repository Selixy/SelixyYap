#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MediaOffers {
    pub copy_image: bool,
    pub save: bool,
    pub link: bool,
}

pub fn media_offers(video: bool, preview: bool, link: bool) -> MediaOffers {
    MediaOffers {
        copy_image: link && !video && !preview,
        save: !preview,
        link,
    }
}
