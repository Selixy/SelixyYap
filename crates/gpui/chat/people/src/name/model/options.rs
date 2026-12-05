use gpui::{FontWeight, SharedString};

use super::Name;

impl Name {
    pub fn effect(mut self, effect: bool) -> Self {
        self.effect = effect;
        self
    }

    pub fn base(mut self, base: u32) -> Self {
        self.base = Some(base);
        self
    }

    pub fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }

    pub fn hover_group(mut self, group: impl Into<SharedString>) -> Self {
        self.zone = Some(group.into());
        self
    }

    pub fn looped(mut self, looped: bool) -> Self {
        self.looped = looped;
        self
    }

    pub fn weight(mut self, weight: FontWeight) -> Self {
        self.weight = weight;
        self
    }
}
