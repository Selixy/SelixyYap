use selixyyap_core::{
    application::{AppState, Relation},
    i18n::{later, tr},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tab {
    Board,
    Activity,
    Wishlist,
    Friends,
    Servers,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    None,
    Add,
    Sent,
    Accept,
    Friends,
}

impl Offer {
    pub fn of(state: &AppState, user: &str) -> Self {
        if !discord_profile(user) {
            return Offer::None;
        }
        match state.relation(user) {
            Relation::Friend => Offer::Friends,
            Relation::Stranger if state.is_blocked(user) => Offer::None,
            Relation::Stranger => Offer::Add,
            Relation::Outgoing => Offer::Sent,
            Relation::Incoming => Offer::Accept,
            Relation::Me | Relation::Bot => Offer::None,
        }
    }

    pub fn label(self) -> Option<&'static str> {
        let key = match self {
            Offer::None => return None,
            Offer::Friends => later("profile.look.friends"),
            Offer::Sent => later("profile.look.friend_request_sent"),
            Offer::Accept => later("profile.look.accept_friend_request"),
            Offer::Add => later("profile.look.add_friend"),
        };
        Some(tr(key))
    }
}

pub fn discord_profile(user: &str) -> bool {
    !user.is_empty() && !user.starts_with('@')
}
