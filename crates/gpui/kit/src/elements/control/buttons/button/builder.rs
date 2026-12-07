use gpui::{AnyElement, ClickEvent, ElementId, IntoElement, SharedString, StyleRefinement};

use crate::{ButtonKind, ButtonSize, Icon, Listener};

#[derive(IntoElement)]
pub struct Button {
    pub(super) id: ElementId,
    pub(super) label: SharedString,
    pub(super) kind: ButtonKind,
    pub(super) size: ButtonSize,
    pub(super) icon: Option<Icon>,
    pub(super) emoji: Option<AnyElement>,
    pub(super) trailing: Option<Icon>,
    pub(super) disabled: bool,
    pub(super) click: Option<Listener<ClickEvent>>,
    pub(super) style: StyleRefinement,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: ButtonKind::default(),
            size: ButtonSize::default(),
            icon: None,
            emoji: None,
            trailing: None,
            disabled: false,
            click: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn kind(mut self, kind: ButtonKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn emoji(mut self, emoji: impl IntoElement) -> Self {
        self.emoji = Some(emoji.into_any_element());
        self
    }

    pub fn trailing_icon(mut self, icon: Icon) -> Self {
        self.trailing = Some(icon);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
