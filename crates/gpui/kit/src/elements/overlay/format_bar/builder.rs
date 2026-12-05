use gpui::{ElementId, IntoElement, Pixels, Point};

use crate::{Icon, Listener, metrics};

pub(super) enum Item {
    Tool {
        icon: Icon,
        pressed: bool,
        press: Listener<()>,
    },
    Divider,
}

impl Item {
    pub(super) fn width(&self) -> f32 {
        match self {
            Self::Tool { .. } => metrics::FORMAT_BAR_BUTTON,
            Self::Divider => 1.0 + 2.0 * metrics::FORMAT_BAR_DIVIDER_MARGIN,
        }
    }
}

#[derive(IntoElement)]
pub struct FormatBar {
    pub(super) id: ElementId,
    pub(super) top_center: Point<Pixels>,
    pub(super) items: Vec<Item>,
}

impl FormatBar {
    pub fn new(id: impl Into<ElementId>, top_center: Point<Pixels>) -> Self {
        Self {
            id: id.into(),
            top_center,
            items: Vec::new(),
        }
    }

    pub fn tool(
        mut self,
        icon: Icon,
        pressed: bool,
        press: impl Fn(&mut gpui::Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.items.push(Item::Tool {
            icon,
            pressed,
            press: std::rc::Rc::new(move |(), window, cx| press(window, cx)),
        });
        self
    }

    pub fn divider(mut self) -> Self {
        self.items.push(Item::Divider);
        self
    }
}
