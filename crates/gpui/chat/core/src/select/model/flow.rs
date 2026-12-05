use std::ops::Range;

use gpui::{Pixels, Point};

pub trait Flow {
    fn length(&self) -> usize;
    fn nearest(&self, point: Point<Pixels>) -> usize;
    fn word(&self, index: usize) -> Range<usize>;
    fn line(&self, index: usize) -> Range<usize>;
    fn text(&self, range: Range<usize>) -> String;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Grain {
    #[default]
    Char,
    Word,
    Line,
}

impl Grain {
    pub fn of(clicks: usize) -> Self {
        match clicks {
            0 | 1 => Self::Char,
            2 => Self::Word,
            _ => Self::Line,
        }
    }

    pub fn unit(self, flow: &dyn Flow, index: usize) -> Range<usize> {
        match self {
            Self::Char => index..index,
            Self::Word => flow.word(index),
            Self::Line => flow.line(index),
        }
    }
}
