use selixyyap_core::{chat::CustomEmoji, emoji as names};

pub const EMOJI_CELL: f32 = 48.0;
pub const EMOJI_GLYPH: u32 = 40;
pub const EMOJI_HEADING: f32 = 32.0;
pub const EMOJI_INSET: f32 = 8.0;
pub const EMOJI_SECTION_GAP: f32 = 12.0;

#[derive(Clone, Debug)]
pub enum Face {
    Unicode(&'static str),
    Custom(CustomEmoji),
}

impl Face {
    pub fn key(&self) -> String {
        match self {
            Self::Unicode(key) => (*key).to_owned(),
            Self::Custom(emoji) => names::custom_key(emoji),
        }
    }
}

pub enum EmojiMark {
    Star,
    Clock,
    Face(Face),
    Icon(String),
}

pub enum EmojiItem {
    Heading(String),
    Cell {
        face: Face,
        usable: bool,
        favorite: bool,
    },
}
