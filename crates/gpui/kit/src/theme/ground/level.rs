use selixyyap_theme::{
    gradient::Overlays,
    theme::{Colour, Theme},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Lowest,
    Lower,
    Low,
    Chat,
    High,
    Higher,
    Highest,
}

impl Level {
    pub const COUNT: usize = 7;
    pub const ALL: [Self; Self::COUNT] = [
        Self::Lowest,
        Self::Lower,
        Self::Low,
        Self::Chat,
        Self::High,
        Self::Higher,
        Self::Highest,
    ];

    pub fn surface(self, theme: &Theme) -> Colour {
        match self {
            Self::Lowest | Self::Higher => theme.rail,
            Self::High => theme.sidebar,
            Self::Lower | Self::Low | Self::Chat => theme.chat,
            Self::Highest => theme.panel,
        }
    }

    pub(super) fn opacity(self, overlays: &Overlays) -> f32 {
        match self {
            Self::Lowest => overlays.lowest,
            Self::Lower => overlays.lower,
            Self::Low => overlays.low,
            Self::Chat => overlays.chat,
            Self::High => overlays.high,
            Self::Higher => overlays.higher,
            Self::Highest => overlays.highest,
        }
    }
}
