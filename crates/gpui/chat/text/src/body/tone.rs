use gpui::Hsla;
use selixyyap_gpui_kit::{Theme, color, rgb_color};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Mention,
    Text,
    Muted,
}

impl Tone {
    const ALL: [Self; 3] = [Self::Mention, Self::Text, Self::Muted];

    pub const fn rgb(self) -> u32 {
        match self {
            Self::Mention => 0x00_0001,
            Self::Text => 0x00_0002,
            Self::Muted => 0x00_0003,
        }
    }

    pub fn resolve(rgb: u32, theme: &Theme) -> Hsla {
        match Self::ALL.into_iter().find(|tone| tone.rgb() == rgb) {
            Some(Self::Mention) => color(theme.mention()),
            Some(Self::Text) => color(theme.text),
            Some(Self::Muted) => color(theme.muted),
            None => rgb_color(rgb),
        }
    }
}
