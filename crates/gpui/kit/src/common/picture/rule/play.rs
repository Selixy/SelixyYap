use super::{Animations, Stickers};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Media,
    Emoji,
    Sticker,
    StickerChoice,
    Card,
    Listed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::common::picture) enum Play {
    Free,
    Hover,
    Held,
}

fn free_when(free: bool) -> Play {
    if free { Play::Free } else { Play::Hover }
}

pub(in crate::common::picture) fn play_of(motion: Motion, settings: Animations) -> Play {
    let calm = settings.reduced;
    match motion {
        Motion::Media => free_when(settings.gifs && !calm),
        Motion::Emoji if settings.emoji && !calm => Play::Free,
        Motion::Emoji => Play::Held,
        Motion::Sticker | Motion::StickerChoice if settings.stickers == Stickers::Never => {
            Play::Held
        }
        Motion::Sticker => free_when(settings.stickers == Stickers::Always && !calm),
        Motion::StickerChoice => Play::Hover,
        Motion::Card => free_when(!calm),
        Motion::Listed => free_when(settings.lists && !calm),
    }
}
