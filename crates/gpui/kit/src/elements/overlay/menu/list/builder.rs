use gpui::{AnyElement, App, ElementId, IntoElement, SharedString, StyleRefinement, Window};

use super::sub::Open;
use crate::{Dismiss, MenuItem};

pub(super) enum MenuEntry {
    Item(Box<MenuItem>),
    Separator,
    Group(SharedString),
    Element(AnyElement),
}

#[derive(IntoElement)]
pub struct Menu {
    pub(super) id: ElementId,
    pub(super) entries: Vec<MenuEntry>,
    pub(super) dismiss: Option<Dismiss>,
    pub(super) nested: bool,
    pub(super) above: Option<Open>,
    pub(super) style: StyleRefinement,
}

impl Menu {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            entries: Vec::new(),
            dismiss: None,
            nested: false,
            above: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn item(mut self, item: MenuItem) -> Self {
        if item.ruled {
            self.entries.push(MenuEntry::Separator);
        }
        self.entries.push(MenuEntry::Item(Box::new(item)));
        self
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(MenuEntry::Separator);
        self
    }

    pub fn group(mut self, label: impl Into<SharedString>) -> Self {
        self.entries.push(MenuEntry::Group(label.into()));
        self
    }

    pub fn element(mut self, element: impl IntoElement) -> Self {
        self.entries.push(MenuEntry::Element(element.into_any_element()));
        self
    }

    pub fn on_dismiss(mut self, dismiss: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.dismiss = Some(std::rc::Rc::new(dismiss));
        self
    }
}
