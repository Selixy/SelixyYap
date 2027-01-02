use serde::{Deserialize, Serialize};

use super::*;
use selixyyap_model::chat::{NotifyLevel, ServerFolder};

pub const DEFAULT_LEVEL: NotifyLevel = NotifyLevel::Mentions;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupPlace {
    pub after: String,
    pub folder: Option<String>,
}

struct Entry {
    folder: Option<ServerFolder>,
    servers: Vec<Arc<ChatServer>>,
}

impl AppState {
    pub fn group_level(&self, id: &str) -> NotifyLevel {
        self.group_notify.get(id).copied().unwrap_or(DEFAULT_LEVEL)
    }
}

impl Application {
    pub(super) fn group_servers(&mut self) -> &[Arc<ChatServer>] {
        let rooms = &self.bridge_rooms;
        let mut listed: Vec<(&Arc<ChatRoom>, Vec<String>)> = rooms
            .iter()
            .filter(|room| room.group.community)
            .map(|community| {
                let mut groups: Vec<&Arc<ChatRoom>> = rooms
                    .iter()
                    .filter(|room| room.group.parent.as_deref() == Some(community.id.as_str()))
                    .collect();
                groups.sort_by_key(|room| (room.group.position == 0, room.group.position));
                (community, groups.into_iter().map(|room| room.id.clone()).collect::<Vec<String>>())
            })
            .filter(|(_, channels)| !channels.is_empty())
            .collect();
        listed.extend(
            rooms
                .iter()
                .filter(|room| room.is_large_group() && !room.group.community && !room.in_community())
                .map(|room| (room, vec![room.id.clone()])),
        );
        listed.sort_by(|one, other| one.0.id.cmp(&other.0.id));
        let servers: Vec<ChatServer> = listed
            .into_iter()
            .map(|(room, channels)| {
                let level = self.state.group_level(&room.id);
                ChatServer {
                    id: room.id.clone(),
                    name: room.name.clone(),
                    channels,
                    muted: level != NotifyLevel::All,
                    silent: level == NotifyLevel::Nothing,
                    icon: room.avatar.clone(),
                    ..ChatServer::default()
                }
            })
            .collect();
        chat::share_list(&mut self.bridge_servers, servers);
        &self.bridge_servers
    }

    pub(super) fn settle_places(mut rooms: Vec<ChatRoom>) -> Vec<ChatRoom> {
        let communities: std::collections::HashSet<String> = rooms
            .iter()
            .filter(|room| room.group.community)
            .map(|room| room.id.clone())
            .collect();
        for room in &mut rooms {
            if room.group.parent.as_ref().is_some_and(|parent| !communities.contains(parent)) {
                room.group.parent = None;
            }
            if room.network.is_bridged() {
                room.direct = !room.leaves_dms();
            }
        }
        rooms
    }

    pub(super) fn group_server_of(&self, room: &str) -> Option<&str> {
        self.state
            .servers
            .iter()
            .find(|server| server.is_group() && (server.id == room || server.channels.iter().any(|id| id == room)))
            .map(|server| server.id.as_str())
    }

    pub(super) fn group_server(&self, id: &str) -> bool {
        self.state
            .servers
            .iter()
            .any(|server| server.id == id && server.is_group())
    }

    pub(super) fn group_silences(&self, notification: &chat::Notification) -> bool {
        let Some(server) = self.group_server_of(&notification.room) else {
            return false;
        };
        match self.state.group_level(server) {
            NotifyLevel::All => false,
            NotifyLevel::Mentions => !notification.mention,
            NotifyLevel::Nothing => true,
        }
    }

    pub(super) fn group_server_choices(&self, id: &str, listed: &[MenuChoice]) -> Vec<MenuChoice> {
        let mut choices = vec![];
        if listed.contains(&MenuChoice::MarkRead) {
            choices.push(MenuChoice::MarkRead);
        }
        choices.push(MenuChoice::ServerNotifications);
        choices.extend(
            listed
                .iter()
                .filter(|choice| matches!(choice, MenuChoice::Archive | MenuChoice::Unarchive)),
        );
        choices.extend(self.leave_group_choice(id));
        choices.push(MenuChoice::CopyId);
        choices
    }

    fn leave_group_choice(&self, id: &str) -> Option<MenuChoice> {
        let room = self.state.rooms.iter().find(|room| room.id == id)?;
        if !room.network.messenger().is_some_and(|known| known.leaves_groups) {
            return None;
        }
        if room.group.community {
            Some(MenuChoice::LeaveCommunity)
        } else {
            room.group.is_group.then_some(MenuChoice::LeaveGroup)
        }
    }

    pub(super) fn group_notifications(&self, id: &str) -> Option<chat::ServerNotifications> {
        self.group_server(id).then(|| chat::ServerNotifications {
            own: chat::Notifications {
                muted: false,
                muted_until: None,
                level: self.state.group_notify.get(id).copied(),
                inherited: DEFAULT_LEVEL,
            },
            suppress_everyone: false,
            suppress_roles: false,
            hide_muted: false,
            show_all: None,
            local: true,
        })
    }

    pub(super) fn set_group_layout(
        &mut self,
        places: HashMap<String, GroupPlace>,
        notify: HashMap<String, NotifyLevel>,
    ) -> Vec<Effect> {
        if places == self.state.group_places && notify == self.state.group_notify {
            return vec![];
        }
        self.state.group_places = places;
        self.state.group_notify = notify;
        self.show_lists()
    }

    pub(super) fn change_group(&mut self, id: String, change: chat::NotificationChange) -> Vec<Effect> {
        let chat::NotificationChange::Level(level) = change else {
            return vec![];
        };
        match level {
            Some(level) => self.state.group_notify.insert(id, level),
            None => self.state.group_notify.remove(&id),
        };
        self.show_lists()
    }
}

pub(super) fn merge(
    discord: &[Arc<ChatServer>],
    groups: &[Arc<ChatServer>],
    places: &HashMap<String, GroupPlace>,
) -> Vec<Arc<ChatServer>> {
    let mut entries = entries_of(discord);
    let mut waiting: Vec<&Arc<ChatServer>> = groups.iter().collect();
    while !waiting.is_empty() {
        let before = waiting.len();
        let names: Vec<String> = waiting.iter().map(|group| group.id.clone()).collect();
        waiting.retain(|group| !put(&mut entries, group, places.get(&group.id), &names));
        if waiting.len() == before {
            let group = waiting.remove(0);
            entries.push(Entry {
                folder: None,
                servers: vec![Arc::clone(group)],
            });
        }
    }
    entries.into_iter().flat_map(flatten).collect()
}

fn entries_of(servers: &[Arc<ChatServer>]) -> Vec<Entry> {
    let mut entries: Vec<Entry> = Vec::new();
    for server in servers {
        match entries.last_mut() {
            Some(last) if server.folder.is_some() && last.folder == server.folder => {
                last.servers.push(Arc::clone(server));
            }
            _ => entries.push(Entry {
                folder: server.folder.clone(),
                servers: vec![Arc::clone(server)],
            }),
        }
    }
    entries
}

fn flatten(entry: Entry) -> Vec<Arc<ChatServer>> {
    let folder = entry.folder;
    entry
        .servers
        .into_iter()
        .map(|server| {
            if server.folder == folder {
                server
            } else {
                Arc::new(ChatServer {
                    folder: folder.clone(),
                    ..(*server).clone()
                })
            }
        })
        .collect()
}

fn put(entries: &mut Vec<Entry>, group: &Arc<ChatServer>, place: Option<&GroupPlace>, waiting: &[String]) -> bool {
    let Some(place) = place else {
        return false;
    };
    let after = (!place.after.is_empty()).then_some(place.after.as_str());
    let anchor = after.and_then(|id| {
        entries.iter().enumerate().find_map(|(entry, listed)| {
            let at = listed.servers.iter().position(|server| server.id == id)?;
            Some((entry, at))
        })
    });
    if after.is_some_and(|id| anchor.is_none() && waiting.iter().any(|name| name == id)) {
        return false;
    }
    let folder = place.folder.as_ref().and_then(|id| {
        entries
            .iter()
            .position(|listed| listed.folder.as_ref().is_some_and(|folder| &folder.id == id))
    });
    if let Some(entry) = folder {
        let at = anchor
            .filter(|(found, _)| *found == entry)
            .map_or(0, |(_, at)| at + 1);
        entries[entry].servers.insert(at, Arc::clone(group));
        return true;
    }
    let at = match (after, anchor) {
        (None, _) => 0,
        (Some(_), Some((entry, _))) => entry + 1,
        (Some(_), None) => return false,
    };
    entries.insert(
        at,
        Entry {
            folder: None,
            servers: vec![Arc::clone(group)],
        },
    );
    true
}
