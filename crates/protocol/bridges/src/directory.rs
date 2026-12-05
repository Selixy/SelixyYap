use selixyyap_model::network::Network;
use serde_json::json;

use super::{
    BridgeEvent, PersonInfo,
    actor::{Bridges, Pending},
    members::{chat_members, parse},
    wire::{self, Line},
};
use selixyyap_model::chat::Event;
use selixyyap_i18n::i18n::tr;

pub(super) struct Listed {
    pub room: String,
    pub members: Vec<wire::Member>,
}

impl Bridges {
    pub(super) fn ask_members(&mut self, room: String) {
        let params = json!({"chat": room});
        if !self.request(Network::of(&room), "chat.members", params, Pending::Members { room: room.clone() }) {
            self.members_failed(room, tr("bridges.directory.the_messenger_service_isn_t_running"));
        }
    }

    pub(super) fn ask_person(&mut self, room: String) {
        let params = json!({"chat": room, "id": ""});
        self.request(Network::of(&room), "person.info", params, Pending::Person { room });
    }

    pub(super) fn members_replied(&mut self, room: String, line: &Line) {
        match parse::<Vec<wire::Member>>(line) {
            Ok(members) => {
                self.listed = Some(Listed { room, members });
                self.show_members();
            }
            Err(message) => self.members_failed(room, message),
        }
    }

    fn members_failed(&self, room: String, message: &'static str) {
        self.emit(Event::Members { room, members: Err(message) });
    }

    pub(super) fn show_members(&self) {
        if let Some(listed) = &self.listed {
            let members = chat_members(&listed.members, &self.people);
            self.emit(Event::Members { room: listed.room.clone(), members: Ok(members) });
        }
    }

    pub(super) fn member_learned(&self, id: &str) {
        if self.listed.as_ref().is_some_and(|listed| listed.members.iter().any(|member| member.id == id)) {
            self.show_members();
        }
    }

    pub(super) fn person_replied(&mut self, room: String, line: &Line) {
        let info = parse::<wire::PersonInfo>(line).map(|info| PersonInfo {
            handle: info.handle,
            about: info.about,
            online: info.online,
            last_seen: u64::try_from(info.last_seen).ok().filter(|&at| at > 0),
        });
        self.emit(Event::Bridge(BridgeEvent::Person { room, info }));
    }

    pub(super) fn directory_dropped(&mut self, network: Network) {
        let rooms: Vec<String> = self
            .pending
            .values()
            .filter_map(|pending| match pending {
                Pending::Members { room } if Network::of(room) == network => Some(room.clone()),
                _ => None,
            })
            .collect();
        for room in rooms {
            self.members_failed(room, tr("bridges.directory.the_messenger_service_stopped"));
        }
        let leaving: Vec<String> = self
            .pending
            .values()
            .filter_map(|pending| match pending {
                Pending::Leave { room } if Network::of(room) == network => Some(room.clone()),
                _ => None,
            })
            .collect();
        for room in leaving {
            self.left(room, Some(tr("bridges.directory.the_messenger_service_stopped").to_owned()));
        }
    }
}
