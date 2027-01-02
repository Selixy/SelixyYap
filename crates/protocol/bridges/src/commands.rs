use serde_json::json;

use super::{
    BridgeCommand, BridgeEvent, BridgeStatus,
    actor::{Bridges, Pending},
    linked,
    timeline::{PAGE, Timeline},
    translate,
};
use selixyyap_model::chat::{Command, Event};
use selixyyap_model::network::Network;

pub(super) fn name(network: Network) -> &'static str {
    super::plugin::folder(network).unwrap_or_default()
}

impl Bridges {
    pub fn command(&mut self, command: Command) {
        match command {
            Command::Bridge(command) => self.bridge_command(command),
            Command::Open(room) => self.open_room(room),
            Command::CloseRoom => self.open = None,
            Command::Earlier(room) => self.earlier(&room),
            Command::Send { room, body, reply, files, .. } if Network::of(&room).is_bridged() => {
                let files: Vec<_> = files.iter().map(|file| file.path.clone()).collect();
                let local = self.show_local(&room, &body);
                let params = json!({
                    "chat": room,
                    "text": body,
                    "reply_to": reply.as_deref().map(translate::id_of),
                    "files": files,
                });
                self.request(Network::of(&room), "message.send", params, Pending::Send { room, local });
            }
            Command::Edit { room, item, body } => {
                let params = json!({
                    "chat": room,
                    "message": translate::id_of(&item),
                    "text": body,
                });
                self.request(Network::of(&room), "message.edit", params, Pending::Edit { room, item });
            }
            Command::Delete { room, item } => {
                let id = translate::id_of(&item).to_owned();
                let params = json!({"chat": room, "message": id});
                self.request(Network::of(&room), "message.delete", params, Pending::Delete { room, id });
            }
            Command::React { room, item, key } => {
                let id = translate::id_of(&item).to_owned();
                self.react_shown(&room, &id, &key);
                let params = json!({"chat": room, "message": id, "emoji": key});
                self.request(Network::of(&room), "message.react", params, Pending::React { room, id, key });
            }
            Command::SaveAttachment { room, item, index, path } => {
                self.save_media(&room, &item, index, path);
            }
            Command::MarkRead { room, .. } => self.read(&room, None),
            Command::Typing { room, typing } => {
                let params = json!({"chat": room, "on": typing});
                self.request(Network::of(&room), "chat.typing", params, Pending::Nothing);
            }
            _ => {}
        }
    }

    fn bridge_command(&mut self, command: BridgeCommand) {
        match command {
            BridgeCommand::Link(network) => {
                self.status(network, BridgeStatus::Starting);
                let params = json!({"network": name(network)});
                self.request(network, "login.start", params, Pending::Link { network });
            }
            BridgeCommand::Answer { network, answer } => {
                self.status(network, BridgeStatus::Starting);
                let params = json!({"network": name(network), "answer": answer});
                self.request(network, "login.answer", params, Pending::Link { network });
            }
            BridgeCommand::Resync(network) => {
                if self.spawn(network) {
                    let params = json!({"network": name(network)});
                    self.request(network, "resync", params, Pending::Resync { network });
                } else {
                    self.emit(Event::Bridge(BridgeEvent::Resynced(network)));
                }
            }
            BridgeCommand::Unlink(network) => self.unlink(network),
            BridgeCommand::Pictures(addresses) => self.pictures(addresses),
            BridgeCommand::Media { room, items } => self.fetch_media(&room, items),
            BridgeCommand::Trust { room, trusted } => self.choose_trust(room, trusted),
            BridgeCommand::Protect(protect) => self.protect_media(protect),
            BridgeCommand::Archive { room, archived } => self.archive(&room, archived),
            BridgeCommand::Leave { room } => self.leave(room),
            BridgeCommand::Plugins(programs) => self.plugins(programs),
            BridgeCommand::Members(room) => self.ask_members(room),
            BridgeCommand::Person(room) => self.ask_person(room),
            social => self.social_command(social),
        }
    }

    fn unlink(&mut self, network: Network) {
        self.request(network, "logout", json!({"network": name(network)}), Pending::Unlink { network });
        self.linked.remove(&network);
        linked::save(&self.config.root, &self.linked);
        self.withdraw(network);
    }

    pub(super) fn withdraw(&mut self, network: Network) {
        self.capabilities.remove(&network);
        self.rooms.retain(|_, room| room.network != network);
        self.rooms_changed = true;
        self.flush_rooms();
        if self.open.as_ref().is_some_and(|open| Network::of(&open.room) == network) {
            self.open = None;
        }
        self.status(network, BridgeStatus::Unlinked);
    }

    fn open_room(&mut self, room: String) {
        self.open = None;
        self.listed = None;
        if !Network::of(&room).is_bridged() {
            return;
        }
        let params = json!({"chat": room, "before": "", "limit": PAGE});
        self.open = Some(Timeline::with(room.clone(), self.view_of(&room)));
        self.request(Network::of(&room), "messages.history", params, Pending::History { room: room.clone() });
        self.read(&room, None);
    }

    fn earlier(&mut self, room: &str) {
        let Some(open) = self.open.as_mut().filter(|open| open.room == room) else {
            return;
        };
        if open.loading || open.start {
            return;
        }
        open.loading = true;
        let params = json!({"chat": room, "before": open.before(), "limit": PAGE});
        self.request(Network::of(&room), "messages.history", params, Pending::History { room: room.to_owned() });
    }

    pub(super) fn read(&mut self, room: &str, message: Option<&str>) {
        let Some(known) = self.rooms.get_mut(room) else {
            return;
        };
        if known.unread == 0 && message.is_none() {
            return;
        }
        known.unread = 0;
        self.rooms_changed = true;
        self.flush_rooms();
        let newest = message
            .or_else(|| self.open.as_ref().filter(|open| open.room == room).and_then(Timeline::newest_id))
            .unwrap_or_default()
            .to_owned();
        let params = json!({"chat": room, "message": newest});
        self.request(Network::of(room), "chat.mark_read", params, Pending::Nothing);
    }

    fn archive(&mut self, room: &str, archived: bool) {
        let Some(known) = self.rooms.get_mut(room).filter(|known| known.network.messenger().is_some_and(|messenger| messenger.archives)) else {
            return;
        };
        if known.group.archived != archived {
            known.group.archived = archived;
            self.rooms_changed = true;
            self.flush_rooms();
        }
        let params = json!({"chat": room, "archived": archived});
        self.request(Network::of(room), "chat.archive", params, Pending::Nothing);
    }

    fn leave(&mut self, room: String) {
        let params = json!({"chat": room});
        self.request(Network::of(&room), "chat.leave", params, Pending::Leave { room });
    }

    pub(super) fn left(&mut self, room: String, failed: Option<String>) {
        if failed.is_none() {
            self.rooms.retain(|id, known| *id != room && known.group.parent.as_deref() != Some(room.as_str()));
            self.rooms_changed = true;
            self.flush_rooms();
        }
        self.emit(Event::Left { place: room, result: failed.map_or(Ok(()), Err) });
    }

    fn pictures(&self, addresses: Vec<String>) {
        for address in addresses {
            let events = self.events.clone();
            tokio::task::spawn_blocking(move || {
                let path = address.strip_prefix("file:").unwrap_or(&address);
                if let Some(picture) =
                    selixyyap_model::chat::decode_picture_at(std::path::Path::new(path), 128, 128)
                {
                    let _ = events.send(Event::Picture {
                        url: address,
                        picture: std::sync::Arc::new(picture),
                    });
                }
            });
        }
    }
}
