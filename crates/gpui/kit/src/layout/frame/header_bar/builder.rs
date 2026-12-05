use gpui::{AnyElement, IntoElement, StyleRefinement};

use crate::{Icon, Level};

#[derive(IntoElement)]
pub struct HeaderBar {
    pub(super) level: Level,
    pub(super) icon: Option<Icon>,
    pub(super) leading: Option<AnyElement>,
    pub(super) title: Option<AnyElement>,
    pub(super) subtitle: Option<AnyElement>,
    pub(super) undivided: bool,
    pub(super) controls: bool,
    pub(super) content: Vec<AnyElement>,
    pub(super) tools: Vec<AnyElement>,
    pub(super) style: StyleRefinement,
}

impl HeaderBar {
    pub fn new() -> Self {
        Self {
            level: Level::Lower,
            icon: None,
            leading: None,
            title: None,
            subtitle: None,
            undivided: false,
            controls: false,
            content: Vec::new(),
            tools: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn level(mut self, level: Level) -> Self {
        self.level = level;
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    pub fn subtitle(mut self, subtitle: impl IntoElement) -> Self {
        self.subtitle = Some(subtitle.into_any_element());
        self
    }

    pub fn controls(mut self, controls: impl IntoElement) -> Self {
        self.subtitle = Some(controls.into_any_element());
        self.controls = true;
        self
    }

    pub fn status(mut self, status: impl IntoElement) -> Self {
        self.subtitle = Some(status.into_any_element());
        self.undivided = true;
        self
    }
}
