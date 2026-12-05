use super::{actor::Bridges, view::Media};
use selixyyap_model::network::Network;

impl Bridges {
    pub(super) fn retry_media(&mut self, network: Network) {
        let Some(open) = self.open.as_mut().filter(|open| Network::of(&open.room) == network) else {
            return;
        };
        let before = open.view.media.len();
        open.view.media.retain(|_, media| !matches!(media, Media::Failed));
        if open.view.media.len() != before {
            let room = open.room.clone();
            self.show_again(&room);
        }
    }
}
