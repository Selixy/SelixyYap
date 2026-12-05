use selixyyap_core::{
    application::{AppState, FORWARD_LIMIT},
    chat::ChatRoom,
    i18n::{self, tr},
    network::Network,
};

use super::{Face, Found};

pub fn forward_found<I>(state: &AppState, icon: impl Fn(&ChatRoom) -> I) -> Vec<Found<I>> {
    state
        .forward_places()
        .into_iter()
        .map(|room| {
            let server = state
                .servers
                .iter()
                .find(|server| !room.direct && server.channels.contains(&room.id));
            Found {
                id: room.id.clone(),
                name: room.name.clone(),
                place: match server {
                    _ if room.direct => tr("common.direct_message").to_owned(),
                    Some(server) => server.name.clone(),
                    None => tr("common.channel").to_owned(),
                },
                unread: false,
                mentions: 0,
                face: match server {
                    Some(server) => Face::Server(server.icon.clone()),
                    None if room.direct => Face::Avatar(room.avatar.clone()),
                    None => Face::Icon(icon(room)),
                },
            }
        })
        .collect()
}

pub fn forward_empty(state: &AppState) -> Option<&'static str> {
    let forwarding = state.forwarding.as_ref()?;
    Some(if Network::of(&forwarding.room) == Network::Discord {
        tr("forward.we_searched_far_and_wide_unfortunately_n")
    } else if !forwarding.query.is_empty() {
        tr("forward.no_conversations_match")
    } else {
        tr("forward.there_s_nowhere_to_forward_to_yet_selixy")
    })
}

pub fn forward_hint(chosen: usize) -> String {
    if chosen < FORWARD_LIMIT {
        tr("forward.select_where_you_want_to_share_this_mess").to_owned()
    } else {
        i18n::fill(tr("forward.maximum_places_at_once"), &[&FORWARD_LIMIT])
    }
}

pub fn forward_slowed(state: &AppState, note: &str) -> Option<String> {
    let forwarding = state.forwarding.as_ref()?;
    let slowed: Vec<String> = forwarding
        .chosen
        .iter()
        .filter_map(|id| state.rooms.iter().find(|room| room.id == *id))
        .filter(|room| room.slowed)
        .map(|room| state.destination(room))
        .collect();
    if note.is_empty() {
        return None;
    }
    match slowed.as_slice() {
        [] => None,
        [one] => Some(i18n::fill(
            tr("forward.the_message_you_added_will_not_be_sent_t"),
            &[&one],
        )),
        many => Some(i18n::fill(
            tr("forward.the_message_you_added_will_not_be_sent_t_2"),
            &[&many.join(", ")],
        )),
    }
}

pub fn forward_label(chosen: usize) -> String {
    match chosen {
        0 | 1 => tr("common.send").to_owned(),
        count => i18n::fill(tr("forward.send"), &[&count.min(FORWARD_LIMIT)]),
    }
}
