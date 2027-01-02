use serde::de::DeserializeOwned;
use serde_json::Value;

use super::{
    BridgeEvent, BridgeStatus, AskKind, linked,
    actor::{Bridges, Pending},
    translate,
    wire::{Chat, Contact, Line, Message},
};
use selixyyap_model::chat::{Direction, Event, History, Notification};
use selixyyap_model::network::Network;

pub(super) fn data<T: DeserializeOwned>(line: &Line) -> Option<T> {
    serde_json::from_value(line.data.clone()?).ok()
}

pub(super) fn field(line: &Line, name: &str) -> String {
    line.data
        .as_ref()
        .and_then(|data| data.get(name))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

pub(super) fn network_of(line: &Line) -> Option<Network> {
    Network::from_prefix(&field(line, "network"))
}

impl Bridges {
    pub(super) fn take_in(&mut self, line: Line) {
        if let Some(id) = line.id {
            if let Some(pending) = self.pending.remove(&id) {
                self.replied(pending, line);
            }
        } else if let Some(event) = line.event.clone() {
            self.happened(&event, &line);
        }
    }

    fn replied(&mut self, pending: Pending, line: Line) {
        let failed = line.error.clone();
        match pending {
            Pending::Hello { .. } => {
                if let Some(error) = failed {
                    tracing::warn!(%error, "the sidecar refused hello");
                } else if line.protocol != Some(selixyyap_plugins::CONTRACT) {
                    tracing::warn!(version = ?line.protocol, "the sidecar speaks another contract");
                }
            }
            Pending::Link { network } => {
                if let Some(error) = failed {
                    self.status(network, BridgeStatus::Failed(error));
                }
            }
            Pending::Resync { network } => {
                if let Some(error) = failed {
                    tracing::warn!(%error, "the sidecar couldn't resync");
                }
                self.emit(Event::Bridge(BridgeEvent::Resynced(network)));
            }
            Pending::History { room } => self.history(&room, &line),
            Pending::Leave { room } => self.left(room, failed),
            Pending::Members { room } => self.members_replied(room, &line),
            Pending::Person { room } => self.person_replied(room, &line),
            Pending::Social { network, capability } => self.social_replied(network, capability, &line),
            Pending::Blocklist { network } => self.blocklist_replied(network, &line),
            Pending::RequestList { network } => self.requests_replied(network, &line),
            Pending::Media { room, id, target } => self.media_replied(room, id, target, &line),
            Pending::Send { room, local } => {
                let result = failed.as_ref().map_or(Ok(()), |_| Err("The message wasn't sent."));
                let removed = local.is_some_and(|local| self.open.as_mut().is_some_and(|open| open.remove(&local)));
                if let Some(error) = failed {
                    self.emit(Event::RoomError { room: room.clone(), message: error });
                    if removed {
                        self.show_again(&room);
                    }
                } else if let Some(message) = line
                    .result
                    .clone()
                    .and_then(|value| serde_json::from_value::<Message>(value).ok())
                {
                    self.show_message(&message);
                } else if removed {
                    self.show_again(&room);
                }
                self.emit(Event::SendResult { room, body: String::new(), result });
            }
            Pending::React { room, id, key } => {
                if let Some(error) = failed {
                    self.react_shown(&room, &id, &key);
                    self.emit(Event::RoomError { room, message: error });
                }
            }
            Pending::Delete { room, id } => {
                if let Some(error) = failed {
                    self.emit(Event::RoomError { room, message: error });
                } else {
                    self.deleted(&room, &id);
                }
            }
            Pending::Edit { room, item } => {
                self.emit(Event::EditResult { room, item, result: failed.map_or(Ok(()), Err) });
            }
            Pending::Unlink { network } => {
                if let Some(sidecar) = self.sidecars.remove(&network) {
                    sidecar.stop();
                }
                let sessions = super::plugin::dir(&self.config.root, network)
                    .zip(super::plugin::folder(network))
                    .map(|(data, folder)| data.join(folder));
                if let Some(Err(error)) = sessions.map(std::fs::remove_dir_all) {
                    tracing::warn!(%error, "could not delete an unlinked messenger's sessions");
                }
                if self.linked.is_empty() && self.config.key.is_none() {
                    super::key::forget();
                }
            }
            Pending::Nothing => {
                if let Some(error) = failed {
                    tracing::warn!(%error, "the sidecar refused a request");
                }
            }
        }
    }

    fn history(&mut self, room: &str, line: &Line) {
        let page: Result<Vec<Message>, String> = match (&line.error, &line.result) {
            (Some(error), _) => Err(error.clone()),
            (None, Some(result)) => serde_json::from_value(result.clone()).map_err(|e| e.to_string()),
            (None, None) => Ok(Vec::new()),
        };
        let levels = page.as_ref().ok().map(|page| self.learned(room, page));
        let Some(open) = self.open.as_mut().filter(|open| open.room == room) else {
            return;
        };
        let first = open.before().is_none();
        match page {
            Ok(page) => {
                if let Some(levels) = levels {
                    open.view.levels = levels;
                }
                open.prepend(&page);
                let (items, start) = (open.items(), open.start);
                self.emit(Event::Timeline { room: room.to_owned(), messages: items });
                self.remember_trust();
                self.emit(Event::HistoryLoaded {
                    room: room.to_owned(),
                    direction: if first { Direction::Latest } else { Direction::Earlier },
                    history: History::Loaded { start, present: true },
                });
            }
            Err(message) => {
                open.loading = false;
                self.emit(Event::RoomError { room: room.to_owned(), message });
                self.emit(Event::HistoryLoaded {
                    room: room.to_owned(),
                    direction: if first { Direction::Latest } else { Direction::Earlier },
                    history: History::Failed,
                });
            }
        }
    }

    fn happened(&mut self, event: &str, line: &Line) {
        match event {
            "login.qr" => self.login(line, |line| BridgeStatus::Qr(field(line, "code"))),
            "login.ask" => self.login(line, |line| BridgeStatus::Ask {
                kind: match field(line, "kind").as_str() {
                    "captcha" => AskKind::Captcha,
                    "cookies" => AskKind::Cookies,
                    "password" => AskKind::Password,
                    "pair_code" => AskKind::PairCode,
                    "pin" => AskKind::Pin,
                    _ => AskKind::Code,
                },
                prompt: field(line, "prompt"),
                url: field(line, "url"),
            }),
            "login.failed" => self.login(line, |line| BridgeStatus::Failed(field(line, "reason"))),
            "login.done" => {
                if let Some(network) = network_of(line) {
                    self.linked.insert(network);
                    linked::save(&self.config.root, &self.linked);
                    self.status(network, BridgeStatus::Connecting);
                }
            }
            "account.status" => self.account_status(line),
            "chat.upsert" => {
                if let Some(chat) = data::<Chat>(line) {
                    let mut room = translate::room(&chat);
                    if chat.members == 0
                        && let Some(known) = self.rooms.get(&chat.id)
                    {
                        room.members = known.members;
                        translate::settle(&mut room);
                    }
                    self.sidecar_trusts(&chat.id, chat.trusted);
                    self.rooms.insert(chat.id.clone(), room);
                    self.rooms_changed = true;
                    self.peer_changed(&chat.id);
                }
            }
            "chat.remove" => {
                if self.rooms.remove(&field(line, "id")).is_some() {
                    self.rooms_changed = true;
                }
            }
            "message.new" => {
                if let Some(message) = data::<Message>(line) {
                    self.arrived(&message);
                }
            }
            "message.update" => {
                if let Some(message) = data::<Message>(line) {
                    self.show_message(&message);
                }
            }
            "message.delete" => self.deleted(&field(line, "chat"), &field(line, "id")),
            "history.more" => self.history_more(line),
            "history.unavailable" => {
                let room = field(line, "chat");
                if self.open.as_ref().is_some_and(|open| open.room == room) {
                    self.emit(Event::HistoryUnavailable { room });
                }
            }
            "contact.upsert" => {
                if let Some(contact) = data::<Contact>(line) {
                    self.person(contact);
                }
            }
            "receipt" => self.receipt_event(line),
            social if social.starts_with("blocklist.") || social.starts_with("request.") => {
                self.social_event(social, line);
            }
            "typing" => {
                let names = if line.data.as_ref().and_then(|d| d.get("on")) == Some(&Value::Bool(true)) {
                    vec![self.typist(line)]
                } else {
                    vec![]
                };
                self.emit(Event::Typing { room: field(line, "chat"), names });
            }
            _ => {}
        }
    }

    fn login(&self, line: &Line, status: impl Fn(&Line) -> BridgeStatus) {
        if let Some(network) = network_of(line) {
            self.status(network, status(line));
        }
    }

    fn account_status(&mut self, line: &Line) {
        let Some(network) = network_of(line).filter(|network| self.linked.contains(network)) else {
            return;
        };
        let status = match field(line, "status").as_str() {
            "connected" => BridgeStatus::Connected,
            "connecting" => BridgeStatus::Connecting,
            _ => BridgeStatus::Disconnected(field(line, "reason")),
        };
        let connected = status == BridgeStatus::Connected;
        self.status(network, status);
        self.capabilities_said(network, line);
        if connected {
            self.retry_media(network);
            self.ask_lists(network);
        }
    }

    fn typist(&self, line: &Line) -> String {
        let sender = field(line, "sender");
        let given = field(line, "name");
        if !given.is_empty() {
            return given;
        }
        if let Some(person) = self.people.get(&sender).filter(|person| !person.name.is_empty()) {
            return person.name.clone();
        }
        sender.split('@').next().unwrap_or_default().to_owned()
    }

    pub(super) fn show_message(&mut self, message: &Message) {
        let Some(open) = self.open.as_mut().filter(|open| open.room == message.chat) else {
            return;
        };
        open.upsert(message);
        let items = open.items();
        self.emit(Event::Timeline { room: message.chat.clone(), messages: items });
        self.remember_trust();
    }

    fn arrived(&mut self, message: &Message) {
        self.show_message(message);
        let opened = self.open.as_ref().is_some_and(|open| open.room == message.chat);
        let muted = if let Some(room) = self.rooms.get_mut(&message.chat) {
            let at = message.time.max(0) as u64 * 1000;
            if room.last_activity.is_none_or(|known| known < at) {
                room.last_activity = Some(at);
                room.empty = false;
                self.rooms_changed = true;
            }
            room.muted
        } else {
            false
        };
        if message.mine {
            return;
        }
        if opened {
            self.read(&message.chat, Some(&message.id));
        }
        if !muted && message.time >= self.began {
            let notification: Notification = translate::notification(message);
            self.emit(Event::Notify(notification));
        }
    }

    fn history_more(&mut self, line: &Line) {
        let room = field(line, "chat");
        let batch: Vec<Message> = line
            .data
            .as_ref()
            .and_then(|data| data.get("messages"))
            .and_then(|messages| serde_json::from_value(messages.clone()).ok())
            .unwrap_or_default();
        let more = line.data.as_ref().and_then(|data| data.get("more")) == Some(&Value::Bool(true));
        let levels = self.learned(&room, &batch);
        let Some(open) = self.open.as_mut().filter(|open| open.room == room) else {
            return;
        };
        open.view.levels = levels;
        open.prepend_more(&batch, more);
        let (items, start) = (open.items(), open.start);
        self.emit(Event::Timeline { room: room.clone(), messages: items });
        self.remember_trust();
        self.emit(Event::HistoryLoaded {
            room,
            direction: Direction::Earlier,
            history: History::Loaded { start, present: true },
        });
    }

    pub(super) fn react_shown(&mut self, room: &str, id: &str, key: &str) {
        let Some(open) = self.open.as_mut().filter(|open| open.room == room) else {
            return;
        };
        if open.toggle_reaction(id, key) {
            let items = open.items();
            self.emit(Event::Timeline { room: room.to_owned(), messages: items });
        }
    }

    fn deleted(&mut self, chat: &str, id: &str) {
        let Some(open) = self.open.as_mut().filter(|open| open.room == chat) else {
            return;
        };
        if open.remove(id) {
            let items = open.items();
            self.emit(Event::Timeline { room: chat.to_owned(), messages: items });
        }
    }
}
