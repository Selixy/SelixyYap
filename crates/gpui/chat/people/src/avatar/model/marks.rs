use gpui::Hsla;
use selixyyap_core::network::Network;
use selixyyap_gpui_kit::Motion;

use super::{Avatar, Status};

impl Avatar {
    pub fn status(mut self, status: Option<Status>) -> Self {
        self.status = status;
        self
    }

    pub fn logo(mut self, network: Option<Network>) -> Self {
        self.logo = network.filter(|network| network.is_bridged());
        self
    }

    pub fn ground(mut self, ground: Hsla) -> Self {
        self.ground = Some(ground);
        self
    }

    pub fn moving(mut self, moving: bool) -> Self {
        self.moving = moving;
        self
    }

    pub fn in_card(mut self) -> Self {
        self.motion = Motion::Card;
        self
    }
}
