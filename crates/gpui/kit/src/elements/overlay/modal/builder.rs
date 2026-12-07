use gpui::{AnyElement, ElementId, IntoElement, Pixels, SharedString};

use super::look::ModalSize;
use crate::Dismiss;

#[derive(Default)]
pub struct Decor {
    pub back: Vec<AnyElement>,
    pub front: Vec<AnyElement>,
}

pub type Decorate = Box<dyn FnOnce(Pixels, Pixels) -> Decor>;

#[derive(IntoElement)]
pub struct Modal {
    pub(super) id: ElementId,
    pub(super) title: Option<SharedString>,
    pub(super) subtitle: Option<SharedString>,
    pub(super) size: ModalSize,
    pub(super) content: Vec<AnyElement>,
    pub(super) footer: Vec<AnyElement>,
    pub(super) dismiss: Option<Dismiss>,
    pub(super) decorate: Option<Decorate>,
    pub(super) centered: bool,
    pub(super) palette: bool,
    pub(super) action_bar: bool,
    pub(super) flush: Option<f32>,
}

impl Modal {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: None,
            subtitle: None,
            size: ModalSize::default(),
            content: Vec::new(),
            footer: Vec::new(),
            dismiss: None,
            decorate: None,
            centered: false,
            palette: false,
            action_bar: false,
            flush: None,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn size(mut self, size: ModalSize) -> Self {
        self.size = size;
        self
    }
}
