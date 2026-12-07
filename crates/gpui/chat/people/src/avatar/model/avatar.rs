use gpui::{ElementId, Hsla, IntoElement, SharedString};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::network::Network;
use selixyyap_gpui_kit::{Motion, metrics};

use super::Status;

#[derive(IntoElement)]
pub struct Avatar {
    pub(crate) id: ElementId,
    pub(crate) name: SharedString,
    pub(crate) ctx: ChatContext,
    pub(crate) size: f32,
    pub(crate) picture: Option<SharedString>,
    pub(crate) decoration: Option<SharedString>,
    pub(crate) user: Option<SharedString>,
    pub(crate) status: Option<Status>,
    pub(crate) logo: Option<Network>,
    pub(crate) ground: Option<Hsla>,
    pub(crate) moving: bool,
    pub(crate) motion: Motion,
}

impl Avatar {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>, ctx: ChatContext) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            ctx,
            size: metrics::AVATAR,
            picture: None,
            decoration: None,
            user: None,
            status: None,
            logo: None,
            ground: None,
            moving: false,
            motion: Motion::Listed,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn picture(mut self, url: Option<&str>) -> Self {
        self.picture = url.map(|url| url.to_owned().into());
        self
    }

    pub fn decoration(mut self, url: Option<&str>) -> Self {
        self.decoration = url.map(|url| url.to_owned().into());
        self
    }

    pub fn user(mut self, user: &str) -> Self {
        self.user = Some(user.to_owned().into());
        self
    }
}
