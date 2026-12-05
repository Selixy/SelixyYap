use gpui::{Hsla, IntoElement, SharedString};

use crate::{Icon, metrics};

#[derive(IntoElement)]
pub struct Glyph {
    pub(super) icon: Icon,
    pub(super) size: f32,
    pub(super) color: Option<Hsla>,
    pub(super) hover: Option<(SharedString, Hsla)>,
    pub(super) own_colors: bool,
}

impl Glyph {
    pub fn new(icon: Icon) -> Self {
        Self {
            icon,
            size: metrics::ICON,
            color: None,
            hover: None,
            own_colors: false,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    pub fn group_hover(mut self, group: impl Into<SharedString>, color: Hsla) -> Self {
        self.hover = Some((group.into(), color));
        self
    }

    pub fn own_colors(mut self) -> Self {
        self.own_colors = true;
        self
    }
}
