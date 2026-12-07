use gpui::{AnyElement, App, Corner, ElementId, IntoElement, Pixels, Point, Window};

use crate::{Dismiss, metrics};

#[derive(IntoElement)]
pub struct Popout {
    pub(super) id: ElementId,
    pub(super) position: Point<Pixels>,
    pub(super) anchor: Corner,
    pub(super) bare: bool,
    pub(super) local: bool,
    pub(super) dismiss: Option<Dismiss>,
    pub(super) content: Vec<AnyElement>,
    pub(super) priority: usize,
    pub(super) margin: f32,
}

impl Popout {
    pub fn new(id: impl Into<ElementId>, position: Point<Pixels>) -> Self {
        Self {
            id: id.into(),
            position,
            anchor: Corner::TopLeft,
            bare: false,
            local: false,
            dismiss: None,
            content: Vec::new(),
            priority: 0,
            margin: metrics::FLOATING_WINDOW_MARGIN,
        }
    }

    pub fn anchor(mut self, anchor: Corner) -> Self {
        self.anchor = anchor;
        self
    }

    pub fn local(mut self) -> Self {
        self.local = true;
        self
    }

    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    pub fn on_dismiss(mut self, dismiss: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.dismiss = Some(std::rc::Rc::new(dismiss));
        self
    }
}
