use crate::*;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Run {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub code: bool,
    pub link: Option<String>,
    pub color: Option<u32>,
    pub hidden: bool,
    pub emoji: Option<(String, String)>,
    pub icon: Option<PlaceIcon>,
}

pub const EMOJI_MARK: char = '\u{2003}';
pub const EMOJI_SCALE: f32 = 1.375;

impl Run {
    pub fn same_style(&self, other: &Run) -> bool {
        self.bold == other.bold
            && self.italic == other.italic
            && self.strike == other.strike
            && self.code == other.code
            && self.link == other.link
            && self.color == other.color
            && self.hidden == other.hidden
            && self.emoji.is_none()
            && other.emoji.is_none()
            && self.icon.is_none()
            && other.icon.is_none()
    }
}
