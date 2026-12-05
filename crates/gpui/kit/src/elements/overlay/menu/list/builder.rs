use gpui::{App, ElementId, IntoElement, SharedString, StyleRefinement, Window};

use crate::{Dismiss, MenuItem};

pub(super) enum MenuEntry {
    Item(Box<MenuItem>),
    Separator,
    Group(SharedString),
}

#[derive(IntoElement)]
pub struct Menu {
    pub(super) id: ElementId,
    pub(super) entries: Vec<MenuEntry>,
    pub(super) dismiss: Option<Dismiss>,
    pub(super) style: StyleRefinement,
}

impl Menu {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            entries: Vec::new(),
            dismiss: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn item(mut self, item: MenuItem) -> Self {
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

    pub fn on_dismiss(mut self, dismiss: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.dismiss = Some(std::rc::Rc::new(dismiss));
        self
    }
}
