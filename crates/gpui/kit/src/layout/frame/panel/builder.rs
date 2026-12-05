use gpui::{AnyElement, Hsla, IntoElement, StyleRefinement};

use crate::Level;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelEdge {
    Start,
    End,
}

#[derive(IntoElement)]
pub struct Panel {
    pub(super) width: f32,
    pub(super) surface: Option<Hsla>,
    pub(super) level: Level,
    pub(super) edge: Option<PanelEdge>,
    pub(super) header: Option<AnyElement>,
    pub(super) content: Vec<AnyElement>,
    pub(super) footer: Option<AnyElement>,
    pub(super) style: StyleRefinement,
}

impl Panel {
    pub fn new(width: f32) -> Self {
        Self {
            width,
            surface: None,
            level: Level::High,
            edge: None,
            header: None,
            content: Vec::new(),
            footer: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn surface(mut self, surface: Hsla) -> Self {
        self.surface = Some(surface);
        self
    }

    pub fn level(mut self, level: Level) -> Self {
        self.level = level;
        self
    }

    pub fn edge(mut self, edge: PanelEdge) -> Self {
        self.edge = Some(edge);
        self
    }
}
