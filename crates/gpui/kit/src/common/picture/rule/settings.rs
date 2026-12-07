use gpui::{App, Global};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stickers {
    #[default]
    Always,
    Interaction,
    Never,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Animations {
    pub reduced: bool,
    pub gifs: bool,
    pub emoji: bool,
    pub stickers: Stickers,
    pub lists: bool,
}

impl Global for Animations {}

impl Default for Animations {
    fn default() -> Self {
        Self {
            reduced: false,
            gifs: true,
            emoji: true,
            stickers: Stickers::Always,
            lists: false,
        }
    }
}

pub fn animations(cx: &App) -> Animations {
    cx.try_global::<Animations>().copied().unwrap_or_default()
}
