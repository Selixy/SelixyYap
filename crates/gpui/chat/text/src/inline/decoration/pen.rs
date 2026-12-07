use gpui::{
    Font, FontStyle, FontWeight, Hsla, SharedString, StrikethroughStyle, TextRun, px,
    transparent_black,
};
use selixyyap_gpui_kit::{MentionColors, Theme, color};
use selixyyap_markdown::{Class, Ink, Run};

use crate::{
    Tone,
    inline::{mention_weight, own_ink},
};

const STRIKE_THICKNESS: f32 = 1.0;

#[derive(Clone)]
pub(crate) struct Pen {
    pub(crate) font: Font,
    pub(crate) mono: Option<SharedString>,
    pub(crate) size: f32,
    pub(crate) ink: Hsla,
    pub(crate) theme: Theme,
    pub(crate) mention: MentionColors,
}

impl Pen {
    pub(crate) fn font_of(&self, run: &Run) -> Font {
        let mut font = self.font.clone();
        if let Some(mono) = self.mono.as_ref().filter(|_| run.code) {
            font.family = mono.clone();
        }
        font.weight = mention_weight(Class::of(run), font.weight);
        if run.bold {
            font.weight = FontWeight::BOLD;
        }
        if run.italic {
            font.style = FontStyle::Italic;
        }
        font
    }

    pub(crate) fn ink_of(&self, run: &Run) -> Hsla {
        match Class::of(run).spec().ink {
            Ink::Text => self.ink,
            Ink::Link => color(self.theme.link),
            Ink::Own if run.color == Some(Tone::Mention.rgb()) => self.mention.ink,
            Ink::Own => own_ink(run, self.ink, &self.theme),
            Ink::Cover => color(self.theme.sunken),
        }
    }

    pub(crate) fn text_run(&self, len: usize, run: &Run) -> TextRun {
        let ink = self.ink_of(run);
        TextRun {
            len,
            font: self.font_of(run),
            color: ink,
            background_color: None,
            underline: None,
            strikethrough: run.strike.then(|| StrikethroughStyle {
                thickness: px(STRIKE_THICKNESS),
                color: Some(ink),
            }),
        }
    }

    pub(crate) fn blank(&self, len: usize) -> TextRun {
        TextRun {
            len,
            font: self.font.clone(),
            color: transparent_black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        }
    }
}
