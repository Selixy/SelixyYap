use gpui::{AnyElement, ClickEvent, ElementId, IntoElement, SharedString};

use crate::{Dismiss, Icon, Listener};

#[derive(IntoElement)]
pub struct MenuItem {
    pub(crate) id: ElementId,
    pub(super) label: SharedString,
    pub(super) sublabel: Option<SharedString>,
    pub(super) shortcut: Option<SharedString>,
    pub(super) icon: Option<Icon>,
    pub(super) leading: Option<AnyElement>,
    pub(crate) overlay: bool,
    pub(super) danger: bool,
    pub(super) disabled: bool,
    pub(super) checked: Option<bool>,
    pub(super) radio: Option<bool>,
    pub(super) current: bool,
    pub(super) submenu: bool,
    pub(crate) sub: Vec<MenuItem>,
    pub(super) click: Option<Listener<ClickEvent>>,
    pub(crate) hover: Option<Listener<bool>>,
    pub(crate) dismiss: Option<Dismiss>,
}

impl MenuItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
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

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
