use gpui::{ElementId, FontWeight, IntoElement, SharedString};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::chat::NameStyle;

#[derive(IntoElement)]
pub struct Name {
    pub(crate) id: ElementId,
    pub(crate) text: SharedString,
    pub(crate) ctx: ChatContext,
    pub(crate) color: Option<u32>,
    pub(crate) base: Option<u32>,
    pub(crate) style: Option<NameStyle>,
    pub(crate) user: Option<SharedString>,
    pub(crate) size: Option<f32>,
    pub(crate) weight: FontWeight,
    pub(crate) effect: bool,
    pub(crate) hovered: bool,
    pub(crate) zone: Option<SharedString>,
    pub(crate) looped: bool,
    pub(crate) inherit: bool,
    pub(crate) line: Option<f32>,
}

impl Name {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>, ctx: ChatContext) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            ctx,
            color: None,
            base: None,
            style: None,
            user: None,
            size: None,
            weight: FontWeight::MEDIUM,
            effect: false,
            hovered: false,
            zone: None,
            looped: false,
            inherit: false,
            line: None,
        }
    }

    pub fn color(mut self, color: Option<u32>) -> Self {
        self.color = color;
        self
    }

    pub fn style(mut self, style: Option<NameStyle>) -> Self {
        self.style = style;
        self
    }

    pub fn user(mut self, user: &str) -> Self {
        self.user = Some(user.to_owned().into());
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }
}
