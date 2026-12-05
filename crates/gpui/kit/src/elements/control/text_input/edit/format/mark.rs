use crate::Icon;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextMark {
    Bold,
    Italic,
    Underline,
    Strike,
    Quote,
    Code,
    Spoiler,
}

impl TextMark {
    pub const ALL: [Self; 7] = [
        Self::Bold,
        Self::Italic,
        Self::Underline,
        Self::Strike,
        Self::Quote,
        Self::Code,
        Self::Spoiler,
    ];

    pub const INLINE: [Self; 6] = [
        Self::Bold,
        Self::Underline,
        Self::Strike,
        Self::Spoiler,
        Self::Italic,
        Self::Code,
    ];

    pub fn icon(self) -> Icon {
        match self {
            Self::Bold => Icon::Bold,
            Self::Italic => Icon::Italic,
            Self::Underline => Icon::Underline,
            Self::Strike => Icon::Strikethrough,
            Self::Quote => Icon::Quote,
            Self::Code => Icon::Code,
            Self::Spoiler => Icon::Spoiler,
        }
    }

    pub(super) fn fence(self) -> &'static str {
        match self {
            Self::Bold => "**",
            Self::Italic => "*",
            Self::Underline => "__",
            Self::Strike => "~~",
            Self::Code => "`",
            Self::Spoiler => "||",
            Self::Quote => "> ",
        }
    }
}
