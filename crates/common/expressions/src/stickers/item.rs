pub const STICKER_TILE: f32 = 96.0;
pub const STICKER_BORDER: f32 = 1.0;
pub const STICKER_GAP: f32 = 10.0;
pub const STICKER_SECTION_GAP: f32 = 7.0;
pub const STICKER_PADDING: f32 = 8.0;
pub const STICKER_HEADING: f32 = 32.0;

pub enum StickerMark {
    Clock,
    Icon(String),
    Sticker(String),
}

pub enum StickerItem {
    Heading(String),
    Sticker {
        id: String,
        name: String,
        picture: String,
        usable: bool,
        favorite: bool,
    },
}
