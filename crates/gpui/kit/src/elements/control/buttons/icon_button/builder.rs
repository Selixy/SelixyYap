use gpui::{ClickEvent, ElementId, Hsla, IntoElement, SharedString, StyleRefinement};

use crate::{ButtonSize, Icon, Listener};

#[derive(IntoElement)]
pub struct IconButton {
    pub(super) id: ElementId,
    pub(super) icon: Icon,
    pub(super) size: ButtonSize,
    pub(super) selected: bool,
    pub(super) disabled: bool,
    pub(super) plain: bool,
    pub(super) secondary: bool,
    pub(super) danger: bool,
    pub(super) hover_ground: bool,
    pub(super) glyph: Option<f32>,
    pub(super) ink: Option<Hsla>,
    pub(super) tooltip: Option<SharedString>,
    pub(super) click: Option<Listener<ClickEvent>>,
    pub(super) style: StyleRefinement,
}

impl IconButton {
    pub fn new(id: impl Into<ElementId>, icon: Icon) -> Self {
        Self {
            id: id.into(),
            icon,
            size: ButtonSize::default(),
            selected: false,
            disabled: false,
            plain: false,
            secondary: false,
            danger: false,
            hover_ground: false,
            glyph: None,
            ink: None,
            tooltip: None,
            click: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }
}
