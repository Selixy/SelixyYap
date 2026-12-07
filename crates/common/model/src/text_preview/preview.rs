use std::sync::Arc;

use encoding_rs::{Encoding, UTF_8};

pub const TEXT_HEAD_LAST_BYTE: u64 = 50_000;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum TextState {
    #[default]
    None,
    Loading,
    Ready(Arc<TextPreview>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct TextPreview {
    pub content: String,
    pub left: u64,
}

impl TextState {
    pub fn previews(&self) -> bool {
        *self != Self::None
    }
}

impl TextPreview {
    pub fn from_head(bytes: &[u8], left: u64, content_type: Option<&str>) -> Self {
        let mut content: String = charset(content_type)
            .decode(bytes)
            .0
            .chars()
            .filter(|&character| shown(character))
            .collect();
        if left > 0 {
            content.pop();
        }
        Self { content, left }
    }
}

fn charset(content_type: Option<&str>) -> &'static Encoding {
    content_type
        .and_then(|kind| kind.split("charset=").nth(1))
        .and_then(|label| Encoding::for_label(label.trim_matches(['"', ' ', ';']).as_bytes()))
        .unwrap_or(UTF_8)
}

fn shown(character: char) -> bool {
    let hidden = matches!(
        character,
        '\u{200b}'..='\u{200f}'
            | '\u{2028}'..='\u{202e}'
            | '\u{2060}'..='\u{2069}'
            | '\u{feff}'
    );
    !hidden && (!character.is_control() || matches!(character, '\n' | '\t'))
}
