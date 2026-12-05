use selixyyap_core::application::ProfileEditor;

use crate::{Paint, presets};

const DEFAULT_FONT: u8 = 11;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picker {
    Own,
    Handle(usize),
}

pub struct NameDraft {
    start: (u8, u8, String),
    pub font: u8,
    pub effect: u8,
    pub paint: Paint,
    pub picker: Option<Picker>,
    pub light: bool,
    pub ends: [String; 2],
    pub prism: [String; 5],
}

impl NameDraft {
    pub fn new(font: u8, effect: u8, key: String) -> Self {
        let effect = effect.max(1);
        let mut draft = Self {
            font,
            effect,
            paint: Paint::of(presets(effect)[0]),
            picker: None,
            light: false,
            ends: ["2dafa7".into(), "fec491".into()],
            prism: ["fe9444", "37ee80", "fee048", "ff4ed3", "5966f2"].map(String::from),
            start: (font, effect, key.clone()),
        };
        if !key.is_empty() {
            draft.paint = Paint::of(&key);
            let part = |index: usize| key.split(',').nth(index).unwrap_or_default().to_owned();
            match effect {
                2 => draft.ends = std::array::from_fn(part),
                7 => draft.prism = std::array::from_fn(part),
                _ => {}
            }
        }
        draft
    }

    pub fn of(editor: &ProfileEditor) -> Self {
        let key = editor
            .name_colours
            .iter()
            .map(|colour| format!("{colour:06x}"))
            .collect::<Vec<_>>()
            .join(",");
        Self::new(
            editor.name_font.unwrap_or(DEFAULT_FONT),
            editor.name_effect,
            key,
        )
    }

    pub fn changed(&self) -> bool {
        let (font, effect, key) = &self.start;
        self.font != *font || self.effect != *effect || self.paint.key != *key
    }
}
