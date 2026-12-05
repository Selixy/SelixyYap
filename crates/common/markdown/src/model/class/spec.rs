use crate::Class;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    Text,
    Link,
    Own,
    Cover,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Ground {
    None,
    Tint(f32),
    Panel,
    Cover,
}

#[derive(Clone, Copy)]
pub struct Spec {
    pub ink: Ink,
    pub ground: Ground,
    pub radius: f32,
    pub pad_x: f32,
    pub pad_y: f32,
}

const MENTION_TINT: f32 = 0.16;
const MENTION_RADIUS: f32 = 4.0;
const CODE_RADIUS: f32 = 3.0;
const SPOILER_RADIUS: f32 = 3.0;
const INLINE_PAD_X: f32 = 2.0;

impl Class {
    pub fn spec(self) -> Spec {
        match self {
            Class::Plain => bare(Ink::Text),
            Class::Link => bare(Ink::Link),
            Class::Coloured => bare(Ink::Own),
            Class::Mention => Spec {
                ink: Ink::Own,
                ground: Ground::Tint(MENTION_TINT),
                radius: MENTION_RADIUS,
                pad_x: INLINE_PAD_X,
                pad_y: 0.0,
            },
            Class::Code => Spec {
                ink: Ink::Text,
                ground: Ground::Panel,
                radius: CODE_RADIUS,
                pad_x: INLINE_PAD_X,
                pad_y: 0.0,
            },
            Class::Spoiler => Spec {
                ink: Ink::Cover,
                ground: Ground::Cover,
                radius: SPOILER_RADIUS,
                pad_x: 0.0,
                pad_y: 0.0,
            },
        }
    }
}

fn bare(ink: Ink) -> Spec {
    Spec {
        ink,
        ground: Ground::None,
        radius: 0.0,
        pad_x: 0.0,
        pad_y: 0.0,
    }
}
