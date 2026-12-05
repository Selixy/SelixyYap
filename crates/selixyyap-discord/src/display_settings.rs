use base64::Engine;

use crate::settings::{Field, fields, message, put_bytes, put_field, put_varint};

const TEXT_AND_IMAGES: u64 = 6;
const APPEARANCE: u64 = 13;
const UI_DENSITY: u64 = 12;
const HOUR_CYCLE: u64 = 9;
const VIEW_IMAGE_DESCRIPTIONS: u64 = 7;
const GIF_AUTO_PLAY: u64 = 11;
const ANIMATE_EMOJI: u64 = 14;
const ANIMATE_STICKERS: u64 = 15;
const MESSAGE_DISPLAY_COMPACT: u64 = 17;
const USE_LEGACY_CHAT_INPUT: u64 = 24;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Display {
    pub ui_density: Option<u8>,
    pub hour_cycle: Option<u8>,
    pub message_compact: Option<bool>,
    pub animate_emoji: Option<bool>,
    pub gif_auto_play: Option<bool>,
    pub animate_stickers: Option<u8>,
    pub view_image_descriptions: Option<bool>,
    pub legacy_chat_input: Option<bool>,
}

impl Display {
    pub fn merged(self, update: Display) -> Display {
        Display {
            ui_density: update.ui_density.or(self.ui_density),
            hour_cycle: update.hour_cycle.or(self.hour_cycle),
            message_compact: update.message_compact.or(self.message_compact),
            animate_emoji: update.animate_emoji.or(self.animate_emoji),
            gif_auto_play: update.gif_auto_play.or(self.gif_auto_play),
            animate_stickers: update.animate_stickers.or(self.animate_stickers),
            view_image_descriptions: update
                .view_image_descriptions
                .or(self.view_image_descriptions),
            legacy_chat_input: update.legacy_chat_input.or(self.legacy_chat_input),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edit {
    UiDensity(u8),
    HourCycle(u8),
    MessageCompact(bool),
    AnimateEmoji(bool),
    GifAutoPlay(bool),
    AnimateStickers(u8),
    ViewImageDescriptions(bool),
    LegacyChatInput(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Appearance,
    TextAndImages,
}

impl Part {
    fn number(self) -> u64 {
        match self {
            Self::Appearance => APPEARANCE,
            Self::TextAndImages => TEXT_AND_IMAGES,
        }
    }
}

impl Edit {
    pub fn part(self) -> Part {
        match self {
            Self::UiDensity(_) | Self::HourCycle(_) => Part::Appearance,
            _ => Part::TextAndImages,
        }
    }

    pub fn shown(self) -> Display {
        let mut display = Display::default();
        match self {
            Self::UiDensity(value) => display.ui_density = Some(value),
            Self::HourCycle(value) => display.hour_cycle = Some(value),
            Self::MessageCompact(on) => display.message_compact = Some(on),
            Self::AnimateEmoji(on) => display.animate_emoji = Some(on),
            Self::GifAutoPlay(on) => display.gif_auto_play = Some(on),
            Self::AnimateStickers(value) => display.animate_stickers = Some(value),
            Self::ViewImageDescriptions(on) => display.view_image_descriptions = Some(on),
            Self::LegacyChatInput(on) => display.legacy_chat_input = Some(on),
        }
        display
    }

    fn field(self) -> (u64, Value) {
        match self {
            Self::UiDensity(value) => (UI_DENSITY, Value::Enum(value)),
            Self::HourCycle(value) => (HOUR_CYCLE, Value::Enum(value)),
            Self::MessageCompact(on) => (MESSAGE_DISPLAY_COMPACT, Value::Wrapper(on.into())),
            Self::AnimateEmoji(on) => (ANIMATE_EMOJI, Value::Wrapper(on.into())),
            Self::GifAutoPlay(on) => (GIF_AUTO_PLAY, Value::Wrapper(on.into())),
            Self::AnimateStickers(value) => (ANIMATE_STICKERS, Value::Wrapper(value)),
            Self::ViewImageDescriptions(on) => (VIEW_IMAGE_DESCRIPTIONS, Value::Wrapper(on.into())),
            Self::LegacyChatInput(on) => (USE_LEGACY_CHAT_INPUT, Value::Wrapper(on.into())),
        }
    }
}

enum Value {
    Enum(u8),
    Wrapper(u8),
}

fn wrapped(wrapper: &[u8]) -> u64 {
    fields(wrapper)
        .find_map(|(number, value)| match value {
            Field::Varint(value) if number == 1 => Some(value),
            _ => None,
        })
        .unwrap_or(0)
}

fn flag(text: &[u8], number: u64) -> Option<bool> {
    message(text, number).map(|wrapper| wrapped(wrapper) != 0)
}

fn decode(encoded: &str) -> Option<Vec<u8>> {
    base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .ok()
}

pub fn part(encoded: &str, part: Part) -> Option<Vec<u8>> {
    message(&decode(encoded)?, part.number()).map(<[u8]>::to_vec)
}

pub fn read(encoded: &str) -> Display {
    let Some(data) = decode(encoded) else {
        return Display::default();
    };
    let mut display = Display::default();
    if let Some(appearance) = message(&data, APPEARANCE) {
        display.hour_cycle = Some(0);
        for (number, value) in fields(appearance) {
            match (number, value) {
                (UI_DENSITY, Field::Varint(density)) if density != 0 => {
                    display.ui_density = u8::try_from(density).ok();
                }
                (HOUR_CYCLE, Field::Varint(cycle)) => {
                    display.hour_cycle = u8::try_from(cycle).ok();
                }
                _ => {}
            }
        }
    }
    if let Some(text) = message(&data, TEXT_AND_IMAGES) {
        display.message_compact = flag(text, MESSAGE_DISPLAY_COMPACT);
        display.animate_emoji = flag(text, ANIMATE_EMOJI);
        display.gif_auto_play = flag(text, GIF_AUTO_PLAY);
        display.view_image_descriptions = flag(text, VIEW_IMAGE_DESCRIPTIONS);
        display.legacy_chat_input = flag(text, USE_LEGACY_CHAT_INPUT);
        display.animate_stickers = message(text, ANIMATE_STICKERS)
            .map(|wrapper| u8::try_from(wrapped(wrapper)).unwrap_or(0));
    }
    display
}

pub fn write(current: &[u8], edit: Edit) -> Vec<u8> {
    let (number, value) = edit.field();
    let mut result = Vec::new();
    for (field, kept) in fields(current) {
        if field != number {
            put_field(&mut result, field, &kept);
        }
    }
    match value {
        Value::Enum(0) => {}
        Value::Enum(value) => {
            put_varint(&mut result, number << 3);
            put_varint(&mut result, u64::from(value));
        }
        Value::Wrapper(value) => {
            let mut wrapper = Vec::new();
            if value != 0 {
                put_varint(&mut wrapper, 1 << 3);
                put_varint(&mut wrapper, u64::from(value));
            }
            put_bytes(&mut result, number, &wrapper);
        }
    }
    result
}

pub fn encode(part: Part, bytes: &[u8]) -> String {
    let mut settings = Vec::new();
    put_bytes(&mut settings, part.number(), bytes);
    base64::engine::general_purpose::STANDARD.encode(settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_the_settings_say_and_leaves_the_rest() {
        let text = write(&[], Edit::AnimateEmoji(false));
        let text = write(&text, Edit::AnimateStickers(2));
        let appearance = write(&[], Edit::HourCycle(2));
        let appearance = write(&appearance, Edit::UiDensity(1));
        let mut settings = Vec::new();
        put_bytes(&mut settings, TEXT_AND_IMAGES, &text);
        put_bytes(&mut settings, APPEARANCE, &appearance);
        let read = read(&base64::engine::general_purpose::STANDARD.encode(settings));
        assert_eq!(
            read,
            Display {
                ui_density: Some(1),
                hour_cycle: Some(2),
                animate_emoji: Some(false),
                animate_stickers: Some(2),
                ..Display::default()
            }
        );
    }

    #[test]
    fn a_change_keeps_the_other_fields_and_the_unknown_ones() {
        let mut current = write(&[], Edit::GifAutoPlay(true));
        put_varint(&mut current, 99 << 3);
        put_varint(&mut current, 7);
        let changed = write(&current, Edit::GifAutoPlay(false));
        let again = write(&changed, Edit::MessageCompact(true));
        assert!(
            fields(&again).any(|(number, value)| number == 99 && matches!(value, Field::Varint(7)))
        );
        let encoded = encode(Part::TextAndImages, &again);
        let read = read(&encoded);
        assert_eq!(read.gif_auto_play, Some(false));
        assert_eq!(read.message_compact, Some(true));
    }

    #[test]
    fn automatic_is_the_default_hour_cycle_and_is_not_written() {
        let appearance = write(&write(&[], Edit::HourCycle(1)), Edit::HourCycle(0));
        assert!(appearance.is_empty());
        let encoded = encode(Part::Appearance, &appearance);
        assert_eq!(read(&encoded).hour_cycle, Some(0));
    }
}
