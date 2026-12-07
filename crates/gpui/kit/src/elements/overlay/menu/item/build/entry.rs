use std::ops::Range;

use gpui::{AnyElement, ClickEvent, ElementId, IntoElement, SharedString};

use crate::{Dismiss, Icon, Listener};

#[derive(IntoElement)]
pub struct MenuItem {
    pub(in crate::elements::overlay::menu) ruled: bool,
    pub(crate) id: ElementId,
    pub(in crate::elements::overlay::menu::item) label: SharedString,
    pub(in crate::elements::overlay::menu::item) strong: Vec<Range<usize>>,
    pub(in crate::elements::overlay::menu::item) sublabel: Option<SharedString>,
    pub(in crate::elements::overlay::menu::item) shortcut: Option<SharedString>,
    pub(in crate::elements::overlay::menu::item) icon: Option<Icon>,
    pub(in crate::elements::overlay::menu::item) leading: Option<AnyElement>,
    pub(crate) overlay: bool,
    pub(in crate::elements::overlay::menu::item) danger: bool,
    pub(in crate::elements::overlay::menu::item) disabled: bool,
    pub(in crate::elements::overlay::menu::item) checked: Option<bool>,
    pub(in crate::elements::overlay::menu::item) radio: Option<bool>,
    pub(in crate::elements::overlay::menu::item) current: bool,
    pub(in crate::elements::overlay::menu::item) submenu: bool,
    pub(crate) sub: Vec<MenuItem>,
    pub(in crate::elements::overlay::menu::item) click: Option<Listener<ClickEvent>>,
    pub(crate) hover: Option<Listener<bool>>,
    pub(crate) dismiss: Option<Dismiss>,
    pub(crate) truncate: bool,
}

impl MenuItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            ruled: false,
            id: id.into(),
            label: label.into(),
            strong: Vec::new(),
            sublabel: None,
            shortcut: None,
            icon: None,
            leading: None,
            overlay: false,
            danger: false,
            disabled: false,
            checked: None,
            radio: None,
            current: false,
            submenu: false,
            sub: Vec::new(),
            click: None,
            hover: None,
            dismiss: None,
            truncate: false,
        }
    }

    pub fn sublabel(mut self, sublabel: impl Into<SharedString>) -> Self {
        self.sublabel = Some(sublabel.into());
        self
    }

    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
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
}
