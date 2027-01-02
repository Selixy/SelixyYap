use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ArchivedKind {
    Server,
    Channel,
    Dm,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ArchivedItem {
    pub id: String,
    pub name: String,
    pub kind: ArchivedKind,
    pub source: Option<Network>,
    pub server: Option<String>,
    pub avatar: Option<String>,
    pub unread: bool,
    pub mentions: u64,
}

impl AppState {
    pub fn room_archived(&self, room: &ChatRoom) -> bool {
        room.group.archived || self.archived.contains(&room.id)
    }

    pub fn is_archived(&self, id: &str) -> bool {
        self.archived.contains(id)
            || self
                .servers
                .iter()
                .any(|server| server.id == id && self.in_archive_folder(server))
            || self
                .rooms
                .iter()
                .any(|room| room.id == id && room.group.archived)
    }

    pub(super) fn archive_hides(&self, room: &ChatRoom, in_archived_server: bool) -> bool {
        !in_archived_server
            && self.room_archived(room)
            && self.selected.as_ref() != Some(&room.id)
    }

    pub fn server_hidden(&self, id: &str) -> bool {
        self.is_archived(id) && self.navigation != Navigation::Server(id.to_owned())
    }

    pub(super) fn archive_choice(&self, id: &str) -> MenuChoice {
        if self.is_archived(id) {
            MenuChoice::Unarchive
        } else {
            MenuChoice::Archive
        }
    }

    pub fn archived_items(&self) -> Vec<ArchivedItem> {
        let mut items: Vec<ArchivedItem> = Vec::new();
        for server in self.servers.iter().filter(|server| self.is_archived(&server.id)) {
            let counted = self
                .rooms
                .iter()
                .filter(|room| server.channels.contains(&room.id));
            let (unread, mentions) = counted.fold((false, 0), |(unread, mentions), room| {
                (unread || room.unread > 0, mentions + room.mentions)
            });
            items.push(ArchivedItem {
                id: server.id.clone(),
                name: server.name.clone(),
                kind: ArchivedKind::Server,
                source: server.source(),
                server: None,
                avatar: server.icon.clone(),
                unread,
                mentions,
            });
        }
        for room in self.rooms.iter().filter(|room| self.room_archived(room)) {
            let owner = self
                .servers
                .iter()
                .find(|server| server.channels.contains(&room.id));
            if owner.is_some_and(|server| server.id == room.id || self.is_archived(&server.id)) {
                continue;
            }
            if !room.direct && owner.is_none() {
                continue;
            }
            items.push(ArchivedItem {
                id: room.id.clone(),
                name: room.name.clone(),
                kind: if room.direct {
                    ArchivedKind::Dm
                } else {
                    ArchivedKind::Channel
                },
                source: Some(room.network),
                server: owner.map(|server| server.name.clone()),
                avatar: room.avatar.clone(),
                unread: room.unread > 0,
                mentions: room.mentions,
            });
        }
        items.sort_by(|one, other| {
            (one.kind, one.name.to_lowercase()).cmp(&(other.kind, other.name.to_lowercase()))
        });
        items
    }
}

impl Application {
    pub(super) fn archive(&mut self, id: String, archived: bool) -> Vec<Effect> {
        if self.state.preview {
            return vec![];
        }
        let known = self.state.servers.iter().any(|server| server.id == id)
            || self.state.rooms.iter().any(|room| room.id == id);
        if !known {
            return vec![];
        }
        self.state.archived.remove(&id);
        #[cfg(feature = "discord")]
        if self.discord_folder_archive(&id, archived) {
            let mut effects = self.archive_discord_server(&id, archived);
            if archived {
                effects.extend(self.leave_archived(&id));
            }
            self.state.people_changed();
            return effects;
        }
        let synced = self
            .bridge_rooms
            .iter()
            .position(|room| room.id == id && room.network.messenger().is_some_and(|known| known.archives) && !room.group.community);
        let mut effects = vec![];
        match synced {
            Some(index) => {
                Arc::make_mut(&mut self.bridge_rooms[index]).group.archived = archived;
                effects.push(Effect::Backend(Command::Bridge(
                    selixyyap_model::bridges::BridgeCommand::Archive {
                        room: id.clone(),
                        archived,
                    },
                )));
            }
            None if archived => {
                self.state.archived.insert(id.clone());
            }
            None => {}
        }
        if archived {
            effects.extend(self.leave_archived(&id));
        }
        self.state.people_changed();
        if synced.is_some() {
            effects.extend(self.show_lists());
        }
        effects
    }

    fn leave_archived(&mut self, id: &str) -> Vec<Effect> {
        if self.state.navigation == Navigation::Server(id.to_owned()) {
            return self.navigate(Navigation::DirectMessages);
        }
        if self.state.selected.as_deref() == Some(id) {
            return self.deselect();
        }
        vec![]
    }

    pub(super) fn set_archived(&mut self, ids: Vec<String>) -> Vec<Effect> {
        let ids: std::collections::BTreeSet<String> = ids.into_iter().collect();
        if ids != self.state.archived {
            self.state.archived = ids;
            self.state.people_changed();
        }
        vec![]
    }

    pub(super) fn open_archives(&mut self) -> Vec<Effect> {
        let mut effects = self.navigate(Navigation::DirectMessages);
        effects.extend(self.open_dm_screen(DmScreen::Archives));
        effects
    }
}
