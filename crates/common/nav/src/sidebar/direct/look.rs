// La présence d'un message privé et ce que dit la ligne sous son nom.

use selixyyap_core::{
    chat::{ChatRoom, Presence},
    i18n::{fill, tr},
    network::Network,
};

pub enum DirectStatus<'a> {
    Members(String),
    Activity(Option<&'a str>),
}

pub fn direct_presence(room: &ChatRoom) -> Option<Presence> {
    if room.person.is_some() && room.network == Network::Discord {
        room.presence.or(Some(Presence::Offline))
    } else {
        room.presence
    }
}

pub fn direct_status(room: &ChatRoom) -> Option<DirectStatus<'_>> {
    if !room.direct || room.network != Network::Discord {
        None
    } else if room.person.is_none() {
        let members = fill(tr("sidebar.rows.members"), &[&room.members]);
        Some(DirectStatus::Members(members))
    } else {
        Some(DirectStatus::Activity(room.activity.as_deref()))
    }
}
