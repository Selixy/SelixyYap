use std::rc::Rc;

use gpui::{AnyElement, App, ClickEvent, ElementId, IntoElement, MouseDownEvent, StyleRefinement};

use super::ListInks;
use crate::Listener;

#[derive(IntoElement)]
pub struct ListItem {
    pub(super) id: ElementId,
    pub(super) leading: Option<AnyElement>,
    pub(super) label: Option<AnyElement>,
    pub(super) sublabel: Option<AnyElement>,
    pub(super) trailing: Option<AnyElement>,
    pub(super) hover_trailing: Option<AnyElement>,
    pub(super) selected: bool,
    pub(super) unread: bool,
    pub(super) muted: bool,
    pub(super) inks: Option<ListInks>,
    pub(super) click: Option<Listener<ClickEvent>>,
    pub(super) context_menu: Option<Listener<MouseDownEvent>>,
    pub(super) dwell: Option<Rc<dyn Fn(&mut App)>>,
    pub(super) style: StyleRefinement,
}

impl ListItem {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            leading: None,
            label: None,
            sublabel: None,
            trailing: None,
            hover_trailing: None,
            selected: false,
            unread: false,
            muted: false,
            inks: None,
            click: None,
            context_menu: None,
            dwell: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

    pub fn label(mut self, label: impl IntoElement) -> Self {
        self.label = Some(label.into_any_element());
        self
    }

    pub fn sublabel(mut self, sublabel: impl IntoElement) -> Self {
        self.sublabel = Some(sublabel.into_any_element());
        self
    }

    pub fn hover_trailing(mut self, trailing: impl IntoElement) -> Self {
        self.hover_trailing = Some(trailing.into_any_element());
        self
    }

    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_any_element());
        self
    }
}
