use std::rc::Rc;

use selixyyap_chat::Starred;

use crate::session::Session;

impl Session {
    pub(super) fn starred_gifs(&self) -> Starred {
        let favorites = self.state().favorite_gifs.iter().flatten();
        Rc::new(favorites.map(|favorite| favorite.url.clone()).collect())
    }
}
